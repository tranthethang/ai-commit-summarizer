use asum::config::AsumConfig;
use asum::config::schema::parse_and_validate_json;
use asum::summarizer::get_summarizer;
use serde_json::Value;
use std::fs;
use std::path::Path;

const SAMPLE_DIFF: &str = "\
diff --git a/src/lib.rs b/src/lib.rs
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1 +1,2 @@
 pub fn greet() -> &'static str { \"hello\" }
+pub fn farewell() -> &'static str { \"goodbye\" }
";

fn require_env(var_name: &str) -> String {
    match std::env::var(var_name) {
        Ok(val) if !val.trim().is_empty() => val,
        _ => panic!("missing or empty environment variable: {var_name}"),
    }
}

fn find_model_ref(raw: &Value, slug: &str) -> String {
    let prefix = format!("{slug}/");
    if let Some(default_model) = raw["default_model"].as_str()
        && default_model.starts_with(&prefix)
    {
        return default_model.to_string();
    }
    if let Some(fallbacks) = raw["fallback_models"].as_array() {
        for item in fallbacks {
            if let Some(model_ref) = item.as_str()
                && model_ref.starts_with(&prefix)
            {
                return model_ref.to_string();
            }
        }
    }
    panic!("asum.json.example has no model reference for provider '{slug}'");
}

fn load_example_for_provider(
    slug: &str,
    api_key: Option<&str>,
    gcp_project: Option<&str>,
) -> AsumConfig {
    let example_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("asum.json.example");
    let text = fs::read_to_string(&example_path).expect("asum.json.example should be readable");
    let mut raw: Value =
        serde_json::from_str(&text).expect("asum.json.example should be valid JSON");

    // Vertex shares the Gemini model name from the example config.
    let target_ref = if slug == "vertex" {
        let gemini_ref = find_model_ref(&raw, "gemini");
        let model = gemini_ref
            .strip_prefix("gemini/")
            .expect("gemini reference should start with 'gemini/'");
        format!("vertex/{model}")
    } else {
        find_model_ref(&raw, slug)
    };

    raw["default_model"] = Value::String(target_ref);
    raw["fallback_models"] = Value::Array(Vec::new());

    let providers = raw["providers"]
        .as_array_mut()
        .expect("providers should be an array");
    let provider = providers
        .iter_mut()
        .find(|p| p["slug"].as_str() == Some(slug))
        .unwrap_or_else(|| panic!("provider '{slug}' not found in asum.json.example"));

    if let Some(key) = api_key {
        provider["api_key"] = Value::String(key.to_string());
    }
    if let Some(project) = gcp_project {
        let url = provider["url"]
            .as_str()
            .expect("vertex provider should have a url");
        let replaced = url.replace("YOUR_GCP_PROJECT_ID", project);
        provider["url"] = Value::String(replaced);
    }

    let updated = serde_json::to_string(&raw).expect("updated example JSON should serialize");
    parse_and_validate_json(&updated).expect("updated example config should validate")
}

async fn run_smoke(config: AsumConfig, slug: &str) {
    let summarizer = get_summarizer(config, false)
        .await
        .unwrap_or_else(|e| panic!("failed to build summarizer for {slug}: {e:#}"));
    let summary = summarizer
        .summarize(SAMPLE_DIFF)
        .await
        .unwrap_or_else(|e| panic!("smoke request failed for {slug}: {e:#}"));
    assert!(
        !summary.trim().is_empty(),
        "smoke test for {slug} returned an empty summary"
    );
}

#[tokio::test]
#[ignore = "calls live Gemini API; requires GEMINI_API_KEY"]
async fn smoke_gemini() {
    let key = require_env("GEMINI_API_KEY");
    let config = load_example_for_provider("gemini", Some(&key), None);
    run_smoke(config, "gemini").await;
}

#[tokio::test]
#[ignore = "calls live Vertex AI API; requires ASUM_SMOKE_GCP_PROJECT and gcloud auth"]
async fn smoke_vertex() {
    let project = require_env("ASUM_SMOKE_GCP_PROJECT");
    let config = load_example_for_provider("vertex", None, Some(&project));
    run_smoke(config, "vertex").await;
}

#[tokio::test]
#[ignore = "calls live OpenAI API; requires OPENAI_API_KEY"]
async fn smoke_openai() {
    let key = require_env("OPENAI_API_KEY");
    let config = load_example_for_provider("openai", Some(&key), None);
    run_smoke(config, "openai").await;
}

#[tokio::test]
#[ignore = "calls live Anthropic Claude API; requires ANTHROPIC_API_KEY"]
async fn smoke_claude() {
    let key = require_env("ANTHROPIC_API_KEY");
    let config = load_example_for_provider("claude", Some(&key), None);
    run_smoke(config, "claude").await;
}
