use asum::config::{ApiType, AsumConfig, DiffReductionMode, ResolvedModel};
use asum::summarizer::{Summarizer, clean_ai_response, generate_prompt, get_summarizer};
use std::collections::BTreeMap;

mockall::mock! {
    pub Summarizer {}
    #[async_trait::async_trait]
    impl Summarizer for Summarizer {
        async fn summarize(&self, diff: &str) -> anyhow::Result<String>;
    }
}

fn make_config(api_type: ApiType, slug: &str, model: &str, url: &str) -> AsumConfig {
    AsumConfig {
        primary: ResolvedModel {
            slug: slug.to_string(),
            api_type,
            model: model.to_string(),
            url: url.to_string(),
            api_key: Some("test_key".to_string()),
            auth: None,
            headers: BTreeMap::new(),
            extra_body: None,
            max_output_tokens: Some(100),
            reasoning: None,
            temperature: Some(0.7),
            top_p: Some(1.0),
        },
        fallbacks: vec![],
        max_diff_length: 1000,
        git_extensions: vec![],
        enable_tree_view: true,
        diff_reduction_mode: DiffReductionMode::File,
        max_hunks_per_file: 3,
        system_prompt: "sys".to_string(),
        user_prompt: "user {{diff}}".to_string(),
    }
}

#[test]
fn test_generate_prompt_table_driven() {
    let cases = [
        ("Changes: {{diff}}", "fix bug", "Changes: fix bug"),
        ("{{diff}} only", "feat", "feat only"),
        ("no placeholder", "anything", "no placeholder"),
    ];
    for (template, diff, expected) in cases {
        assert_eq!(generate_prompt(template, diff), expected);
    }
}

#[test]
fn test_clean_ai_response() {
    let raw = "  fix: some bug  \n\n  Input diff:\n  Result description  ";
    let cleaned = clean_ai_response(raw).unwrap();
    assert_eq!(cleaned, "fix: some bug\nResult description");

    let raw_diff = "feat: add feature\nDiff to analyze:\nDone";
    let cleaned_diff = clean_ai_response(raw_diff).unwrap();
    assert_eq!(cleaned_diff, "feat: add feature\nDone");

    let raw_empty = "\n\n  Input diff  \n  Diff to analyze  \n";
    assert!(clean_ai_response(raw_empty).is_err());
}

#[tokio::test]
async fn test_get_summarizer_builds_all_api_types() {
    for (api_type, slug, model) in [
        (ApiType::OpenAi, "openai", "gpt-5.4"),
        (ApiType::Gemini, "gemini", "gemini-2.5-flash"),
        (ApiType::Claude, "claude", "claude-sonnet-4-6"),
    ] {
        let config = make_config(api_type, slug, model, "http://127.0.0.1:9/v1");
        let result = get_summarizer(config, false).await;
        assert!(result.is_ok(), "failed to build summarizer for {slug}");
    }
}

#[tokio::test]
async fn test_summarize_with_mock() {
    let mut mock = MockSummarizer::new();
    mock.expect_summarize()
        .with(mockall::predicate::eq("fake diff"))
        .times(1)
        .returning(|_| Ok("feat: mock summary".to_string()));

    let result = mock.summarize("fake diff").await.unwrap();
    assert_eq!(result, "feat: mock summary");
}

#[tokio::test]
async fn test_check_response_status() {
    let client = reqwest::Client::new();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let url = format!("http://{}", addr);

    tokio::spawn(async move {
        if let Ok((mut socket, _)) = listener.accept().await {
            let response = "HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 0\r\n\r\n";
            let _ = tokio::io::AsyncWriteExt::write_all(&mut socket, response.as_bytes()).await;
            let _ = tokio::io::AsyncWriteExt::shutdown(&mut socket).await;
        }
        if let Ok((mut socket, _)) = listener.accept().await {
            let response = "HTTP/1.1 400 Bad Request\r\nConnection: close\r\nContent-Length: 17\r\nContent-Type: text/plain\r\n\r\nBad Request Error";
            let _ = tokio::io::AsyncWriteExt::write_all(&mut socket, response.as_bytes()).await;
            let _ = tokio::io::AsyncWriteExt::shutdown(&mut socket).await;
        }
    });

    let res_ok = client.get(&url).send().await.unwrap();
    let checked_ok = asum::summarizer::check_response_status(res_ok, "TestProvider").await;
    assert!(checked_ok.is_ok());

    let res_err = client.get(&url).send().await.unwrap();
    let checked_err = asum::summarizer::check_response_status(res_err, "TestProvider").await;
    assert!(checked_err.is_err());
    let err_str = checked_err.unwrap_err().to_string();
    assert!(
        err_str.contains("TestProvider returned error: 400")
            && err_str.contains("Bad Request Error"),
        "Actual error string did not match expected: {}",
        err_str
    );
}
