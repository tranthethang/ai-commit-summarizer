use asum::config::schema::{ApiType, AuthMode, ResolvedModel};
use asum::summarizer::Summarizer;
use asum::summarizer::api::gemini::GeminiClient;
use asum::summarizer::api::{ApiContext, build_client};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

fn sample_gemini_model(url: String) -> ResolvedModel {
    ResolvedModel {
        slug: "gemini".to_string(),
        api_type: ApiType::Gemini,
        model: "gemini-2.5-flash".to_string(),
        url,
        api_key: Some("gem-key".to_string()),
        auth: None,
        headers: BTreeMap::new(),
        extra_body: None,
        max_output_tokens: Some(2048),
        reasoning: Some("medium".to_string()),
        temperature: Some(0.3),
        top_p: Some(0.95),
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
async fn test_gemini_request_path_header_generation_config_and_thought_filtering() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let req = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"candidates\":[{\"finishReason\":\"STOP\",\"content\":{\"parts\":[{\"thought\":true,\"text\":\"internal reasoning\"},{\"text\":\"feat(api): add gemini client\"}]}}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
        req
    });

    let ctx = ApiContext::new(
        sample_gemini_model(format!("http://{addr}/v1beta")),
        "system prompt".to_string(),
        "diff:\n{{diff}}".to_string(),
        false,
    );
    let client = build_client(ctx).unwrap();
    let out = client.summarize("+let x = 1;").await.unwrap();
    assert_eq!(out, "feat(api): add gemini client");

    let req = server.await.unwrap();
    assert!(req.starts_with("POST /v1beta/models/gemini-2.5-flash:generateContent HTTP/1.1"));
    let lower = req.to_ascii_lowercase();
    assert!(lower.contains("x-goog-api-key: gem-key"));
    assert!(!lower.contains("authorization:"));

    let body_str = req.split("\r\n\r\n").nth(1).unwrap();
    let body: Value = serde_json::from_str(body_str).unwrap();
    assert_eq!(body["generationConfig"]["maxOutputTokens"], 2048);
    assert_eq!(body["generationConfig"]["temperature"], 0.3);
    assert_eq!(body["generationConfig"]["topP"], 0.95);
    assert_eq!(
        body["generationConfig"]["thinkingConfig"]["thinkingLevel"],
        "medium"
    );
}

#[tokio::test]
async fn test_vertex_ai_gcloud_auth_path_and_extra_body_thinking_budget() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();

    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let req = read_http_request(&mut socket).await;
        let response = "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"fix(vertex): use bearer token\"}]}}]}";
        socket.write_all(response.as_bytes()).await.unwrap();
        req
    });

    let mut model = sample_gemini_model(format!(
        "http://{addr}/v1/projects/my-proj/locations/us-central1/publishers/google"
    ));
    model.slug = "vertex".to_string();
    model.api_key = None;
    model.auth = Some(AuthMode::Gcloud);
    model.reasoning = None;
    model.extra_body = Some(json!({
        "generationConfig": {
            "thinkingConfig": {
                "thinkingBudget": 1024
            }
        }
    }));

    let called = Arc::new(AtomicBool::new(false));
    let called_in_closure = Arc::clone(&called);
    let ctx = ApiContext::new(model, "sys".to_string(), "{{diff}}".to_string(), false);
    let client = GeminiClient::with_token_provider(
        ctx,
        Box::new(move || {
            called_in_closure.store(true, Ordering::SeqCst);
            Ok("ya29.test-token".to_string())
        }),
    )
    .unwrap();

    // Token provider must not run at construction time
    assert!(!called.load(Ordering::SeqCst));

    let out = client.summarize("diff").await.unwrap();
    assert_eq!(out, "fix(vertex): use bearer token");
    assert!(called.load(Ordering::SeqCst));

    let req = server.await.unwrap();
    assert!(req.starts_with(
        "POST /v1/projects/my-proj/locations/us-central1/publishers/google/models/gemini-2.5-flash:generateContent HTTP/1.1"
    ));
    let lower = req.to_ascii_lowercase();
    assert!(lower.contains("authorization: bearer ya29.test-token"));
    assert!(!lower.contains("x-goog-api-key:"));

    let body_str = req.split("\r\n\r\n").nth(1).unwrap();
    let body: Value = serde_json::from_str(body_str).unwrap();
    assert_eq!(body["generationConfig"]["maxOutputTokens"], 2048);
    assert_eq!(
        body["generationConfig"]["thinkingConfig"]["thinkingBudget"],
        1024
    );
    assert!(
        body["generationConfig"]["thinkingConfig"]
            .get("thinkingLevel")
            .is_none()
    );
}

#[tokio::test]
async fn test_gemini_error_finish_reasons_and_empty_output() {
    let cases = [
        (
            "MAX_TOKENS",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"candidates\":[{\"finishReason\":\"MAX_TOKENS\",\"content\":{\"parts\":[{\"text\":\"cut\"}]}}]}",
            "MAX_TOKENS",
        ),
        (
            "SAFETY",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"candidates\":[{\"finishReason\":\"SAFETY\",\"content\":{\"parts\":[]}}]}",
            "SAFETY",
        ),
        (
            "empty text",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"candidates\":[{\"finishReason\":\"STOP\",\"content\":{\"parts\":[{\"thought\":true,\"text\":\"only thought\"}]}}]}",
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
            sample_gemini_model(format!("http://{addr}/v1beta")),
            "sys".to_string(),
            "{{diff}}".to_string(),
            false,
        );
        let client = GeminiClient::new(ctx).unwrap();
        let err = client
            .summarize("diff")
            .await
            .expect_err(&format!("case '{name}' should fail"))
            .to_string();
        assert!(err.starts_with("gemini/gemini-2.5-flash:"), "err={err}");
        assert!(err.contains(expected), "case '{name}' err={err}");
    }
}

#[tokio::test]
async fn test_gemini_gcloud_failing_or_empty_token_source() {
    let mut model = sample_gemini_model("http://127.0.0.1:9/v1".to_string());
    model.api_key = None;
    model.auth = Some(AuthMode::Gcloud);

    let ctx_fail = ApiContext::new(
        model.clone(),
        "sys".to_string(),
        "{{diff}}".to_string(),
        false,
    );
    let client_fail =
        GeminiClient::with_token_provider(ctx_fail, Box::new(|| Err(anyhow::anyhow!("no gcloud"))))
            .unwrap();
    let err_fail = format!("{:#}", client_fail.summarize("diff").await.unwrap_err());
    assert!(err_fail.contains("gemini/gemini-2.5-flash"));
    assert!(err_fail.contains("no gcloud"));

    let ctx_empty = ApiContext::new(model, "sys".to_string(), "{{diff}}".to_string(), false);
    let client_empty =
        GeminiClient::with_token_provider(ctx_empty, Box::new(|| Ok("   ".to_string()))).unwrap();
    let err_empty = client_empty
        .summarize("diff")
        .await
        .unwrap_err()
        .to_string();
    assert!(err_empty.starts_with("gemini/gemini-2.5-flash:"));
    assert!(err_empty.contains("empty"));
}
