use asum::config::schema::{ApiType, ResolvedModel};
use asum::summarizer::Summarizer;
use asum::summarizer::api::claude::ClaudeClient;
use asum::summarizer::api::{ApiContext, build_client};
use serde_json::Value;
use std::collections::BTreeMap;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn sample_claude_model(url: String) -> ResolvedModel {
    ResolvedModel {
        slug: "claude".to_string(),
        api_type: ApiType::Claude,
        model: "claude-sonnet-4-6".to_string(),
        url,
        api_key: Some("sk-ant-test".to_string()),
        auth: None,
        headers: BTreeMap::new(),
        extra_body: None,
        max_output_tokens: None,
        reasoning: Some("medium".to_string()),
        temperature: Some(0.2),
        top_p: None,
    }
}

async fn read_http_request(socket: &mut tokio::net::TcpStream) -> String {
    let mut buf = Vec::new();
    let mut chunk = [0_u8; 4096];
    let mut header_end = None;
    let mut content_length = 0_usize;

    loop {
        let n = socket.read(&mut chunk).await.unwrap();
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if header_end.is_none()
            && let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n")
        {
            header_end = Some(pos + 4);
            let headers_str = String::from_utf8_lossy(&buf[..pos]);
            for line in headers_str.lines() {
                if let Some((k, v)) = line.split_once(':')
                    && k.eq_ignore_ascii_case("content-length")
                {
                    content_length = v.trim().parse().unwrap_or(0);
                }
            }
        }
        if let Some(end) = header_end
            && buf.len() >= end + content_length
        {
            break;
        }
    }
    String::from_utf8_lossy(&buf).to_string()
}

#[tokio::test]
async fn test_claude_request_path_headers_body_and_thinking_block_filtering() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let req = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"thinking\",\"thinking\":\"let me think\"},{\"type\":\"text\",\"text\":\"feat(api): add claude client\"}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
        req
    });

    let ctx = ApiContext::new(
        sample_claude_model(format!("http://{addr}/v1")),
        "system prompt".to_string(),
        "diff:\n{{diff}}".to_string(),
        false,
    );
    let client = build_client(ctx).unwrap();
    let out = client.summarize("+fn claude() {}").await.unwrap();
    assert_eq!(out, "feat(api): add claude client");

    let req = server.await.unwrap();
    assert!(req.starts_with("POST /v1/messages HTTP/1.1"));
    let lower = req.to_ascii_lowercase();
    assert!(lower.contains("x-api-key: sk-ant-test"));
    assert!(lower.contains("anthropic-version: 2023-06-01"));

    let body_str = req.split("\r\n\r\n").nth(1).unwrap();
    let body: Value = serde_json::from_str(body_str).unwrap();
    assert_eq!(body["model"], "claude-sonnet-4-6");
    assert_eq!(body["system"], "system prompt");
    assert_eq!(body["max_tokens"], 8192);
    assert_eq!(body["output_config"]["effort"], "medium");
    assert!(body.get("thinking").is_none());
    assert_eq!(body["temperature"], 0.2);
    assert!(body.get("top_p").is_none());
    assert_eq!(body["messages"][0]["role"], "user");
    assert_eq!(body["messages"][0]["content"], "diff:\n+fn claude() {}");
}

#[tokio::test]
async fn test_claude_error_stop_reasons_and_empty_output() {
    let cases = [
        (
            "max_tokens",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"max_tokens\",\"content\":[{\"type\":\"text\",\"text\":\"cut\"}]}",
            "max_tokens",
        ),
        (
            "context window",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"model_context_window_exceeded\",\"content\":[{\"type\":\"text\",\"text\":\"cut\"}]}",
            "model_context_window_exceeded",
        ),
        (
            "refusal",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"refusal\",\"content\":[]}",
            "refusal",
        ),
        (
            "empty text",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"stop_reason\":\"end_turn\",\"content\":[{\"type\":\"thinking\",\"thinking\":\"only thinking\"}]}",
            "empty or invalid",
        ),
    ];

    for (name, response, expected) in cases {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let resp_owned = response.to_string();

        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = read_http_request(&mut socket).await;
            socket.write_all(resp_owned.as_bytes()).await.unwrap();
        });

        let ctx = ApiContext::new(
            sample_claude_model(format!("http://{addr}/v1")),
            "sys".to_string(),
            "{{diff}}".to_string(),
            false,
        );
        let client = ClaudeClient::new(ctx).unwrap();
        let err = client
            .summarize("diff")
            .await
            .expect_err(&format!("case '{name}' should fail"))
            .to_string();
        assert!(err.starts_with("claude/claude-sonnet-4-6:"), "err={err}");
        assert!(err.contains(expected), "case '{name}' err={err}");
    }
}
