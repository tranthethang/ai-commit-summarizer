use asum::config::schema::{ApiType, ResolvedModel};
use asum::summarizer::Summarizer;
use asum::summarizer::api::ApiContext;
use asum::summarizer::api::openai::OpenAiClient;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn sample_model(url: String) -> ResolvedModel {
    ResolvedModel {
        slug: "openai".to_string(),
        api_type: ApiType::OpenAi,
        model: "gpt-5.4".to_string(),
        url,
        api_key: Some("sk-test-key".to_string()),
        auth: None,
        headers: BTreeMap::new(),
        extra_body: None,
        max_output_tokens: Some(1024),
        reasoning: Some("medium".to_string()),
        temperature: Some(0.2),
        top_p: Some(0.9),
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
async fn test_openai_request_path_messages_headers_and_omitted_params() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let req = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"feat(api): add openai client\"}}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
        req
    });

    let mut model = sample_model(format!("http://{addr}/v1/"));
    model.reasoning = None;
    model.temperature = None;
    model.top_p = None;
    model.max_output_tokens = None;

    let ctx = ApiContext::new(
        model,
        "system instructions".to_string(),
        "diff:\n{{diff}}".to_string(),
        false,
    );
    let client = OpenAiClient::new(ctx).unwrap();
    let out = client.summarize("+fn main() {}").await.unwrap();
    assert_eq!(out, "feat(api): add openai client");

    let req = server.await.unwrap();
    assert!(req.starts_with("POST /v1/chat/completions HTTP/1.1"));
    assert!(
        req.to_ascii_lowercase()
            .contains("authorization: bearer sk-test-key")
    );

    let body_str = req.split("\r\n\r\n").nth(1).unwrap();
    let body: Value = serde_json::from_str(body_str).unwrap();
    assert_eq!(body["model"], "gpt-5.4");
    assert_eq!(body["messages"][0]["role"], "system");
    assert_eq!(body["messages"][0]["content"], "system instructions");
    assert_eq!(body["messages"][1]["role"], "user");
    assert_eq!(body["messages"][1]["content"], "diff:\n+fn main() {}");
    assert!(body.get("max_tokens").is_none());
    assert!(body.get("max_completion_tokens").is_none());
    assert!(body.get("reasoning_effort").is_none());
    assert!(body.get("temperature").is_none());
    assert!(body.get("top_p").is_none());
}

#[test]
fn test_openai_max_output_tokens_host_matching() {
    let cases = [
        ("https://api.openai.com/v1", true),
        ("https://api.groq.com/openai/v1", false),
        ("https://api.openai.com.proxy.example/v1", false),
        ("http://127.0.0.1:8080/api.openai.com/v1", false),
    ];

    for (url, expect_completion_tokens) in cases {
        let model = sample_model(url.to_string());
        let ctx = ApiContext::new(model, "sys".to_string(), "{{diff}}".to_string(), false);
        let client = OpenAiClient::new(ctx).unwrap();
        let body = client.build_request_body("diff");
        if expect_completion_tokens {
            assert_eq!(body["max_completion_tokens"], 1024, "url={url}");
            assert!(body.get("max_tokens").is_none(), "url={url}");
        } else {
            assert_eq!(body["max_tokens"], 1024, "url={url}");
            assert!(body.get("max_completion_tokens").is_none(), "url={url}");
        }
        assert_eq!(body["reasoning_effort"], "medium");
    }
}

#[tokio::test]
async fn test_openai_extra_body_deep_merge_header_override_and_no_key() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let req = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"chore: ok\"}}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
        req
    });

    let mut model = sample_model(format!("http://{addr}/v1"));
    model.api_key = None;
    model.headers.insert(
        "Content-Type".to_string(),
        "application/vnd.custom+json".to_string(),
    );
    model
        .headers
        .insert("X-Test".to_string(), "abc".to_string());
    model.extra_body = Some(json!({
        "nested": { "a": 1, "b": 2 },
        "seed": 42
    }));

    let mut base_check = json!({ "nested": { "a": 0, "keep": true } });
    asum::summarizer::api::deep_merge(&mut base_check, model.extra_body.as_ref().unwrap());
    assert_eq!(base_check["nested"]["a"], 1);
    assert_eq!(base_check["nested"]["b"], 2);
    assert_eq!(base_check["nested"]["keep"], true);
    assert_eq!(base_check["seed"], 42);

    let ctx = ApiContext::new(model, "sys".to_string(), "{{diff}}".to_string(), false);
    let client = OpenAiClient::new(ctx).unwrap();
    let out = client.summarize("diff").await.unwrap();
    assert_eq!(out, "chore: ok");

    let req = server.await.unwrap();
    let lower = req.to_ascii_lowercase();
    assert!(!lower.contains("authorization:"));
    assert!(lower.contains("content-type: application/vnd.custom+json"));
    assert!(lower.contains("x-test: abc"));
    let body_str = req.split("\r\n\r\n").nth(1).unwrap();
    let body: Value = serde_json::from_str(body_str).unwrap();
    assert_eq!(body["seed"], 42);
    assert_eq!(body["nested"]["a"], 1);
}

#[tokio::test]
async fn test_openai_rate_limit_retry_succeeds_and_exhausts() {
    // 1. 429 followed by 200 succeeds
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    let count_srv = Arc::clone(&count);

    tokio::spawn(async move {
        for _ in 0..2 {
            let (mut socket, _) = listener.accept().await.unwrap();
            let _ = read_http_request(&mut socket).await;
            let n = count_srv.fetch_add(1, Ordering::SeqCst);
            let resp = if n == 0 {
                "HTTP/1.1 429 Too Many Requests\r\nContent-Type: text/plain\r\n\r\nslow down"
            } else {
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"fix: retried\"}}]}"
            };
            socket.write_all(resp.as_bytes()).await.unwrap();
        }
    });

    let ctx = ApiContext::new(
        sample_model(format!("http://{addr}/v1")),
        "sys".to_string(),
        "{{diff}}".to_string(),
        false,
    )
    .with_retry_base_delay(Duration::from_millis(5));
    let client = OpenAiClient::new(ctx).unwrap();
    assert_eq!(client.summarize("diff").await.unwrap(), "fix: retried");
    assert_eq!(count.load(Ordering::SeqCst), 2);

    // 2. Repeated 429 fails after 3 retries (4 total attempts)
    let listener2 = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr2 = listener2.local_addr().unwrap();
    let count2 = Arc::new(AtomicUsize::new(0));
    let count2_srv = Arc::clone(&count2);

    tokio::spawn(async move {
        for _ in 0..4 {
            let (mut socket, _) = listener2.accept().await.unwrap();
            let _ = read_http_request(&mut socket).await;
            count2_srv.fetch_add(1, Ordering::SeqCst);
            let resp =
                "HTTP/1.1 429 Too Many Requests\r\nContent-Type: text/plain\r\n\r\nstill limited";
            socket.write_all(resp.as_bytes()).await.unwrap();
        }
    });

    let ctx2 = ApiContext::new(
        sample_model(format!("http://{addr2}/v1")),
        "sys".to_string(),
        "{{diff}}".to_string(),
        false,
    )
    .with_retry_base_delay(Duration::from_millis(5));
    let client2 = OpenAiClient::new(ctx2).unwrap();
    let err = client2.summarize("diff").await.unwrap_err().to_string();
    assert!(err.starts_with("openai/gpt-5.4:"), "err={err}");
    assert!(err.contains("429"));
    assert_eq!(count2.load(Ordering::SeqCst), 4);
}

#[tokio::test]
async fn test_openai_content_chunk_list_returns_only_text() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let _ = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":[{\"type\":\"thinking\",\"thinking\":[{\"type\":\"text\",\"text\":\"hmm\"}]},{\"type\":\"text\",\"text\":\"fix: chunked\"}]}}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
    });

    let ctx = ApiContext::new(
        sample_model(format!("http://{addr}/v1")),
        "sys".to_string(),
        "{{diff}}".to_string(),
        false,
    );
    let client = OpenAiClient::new(ctx).unwrap();
    assert_eq!(client.summarize("diff").await.unwrap(), "fix: chunked");
}

#[tokio::test]
async fn test_openai_error_responses() {
    let cases = [
        (
            "truncated",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"length\",\"message\":{\"content\":\"feat: cut\"}}]}",
            "max_output_tokens",
        ),
        (
            "context window",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"model_length\",\"message\":{\"content\":\"feat: cut\"}}]}",
            "model_length",
        ),
        (
            "generation error",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"error\",\"message\":{\"content\":\"feat: cut\"}}]}",
            "finish_reason: error",
        ),
        (
            "filtered",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"content_filter\",\"message\":{\"content\":\"\"}}]}",
            "content_filter",
        ),
        (
            "empty",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"choices\":[{\"finish_reason\":\"stop\",\"message\":{\"content\":\"   \"}}]}",
            "empty or invalid",
        ),
        (
            "http 400",
            "HTTP/1.1 400 Bad Request\r\nContent-Type: text/plain\r\n\r\nbad request",
            "400",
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
            sample_model(format!("http://{addr}/v1")),
            "sys".to_string(),
            "{{diff}}".to_string(),
            false,
        );
        let client = OpenAiClient::new(ctx).unwrap();
        let err = client
            .summarize("diff")
            .await
            .expect_err(&format!("case '{name}' should fail"))
            .to_string();
        assert!(
            err.starts_with("openai/gpt-5.4"),
            "case '{name}' should start with slug/model: {err}"
        );
        assert!(
            err.contains(expected),
            "case '{name}' error '{err}' missing '{expected}'"
        );
    }
}
