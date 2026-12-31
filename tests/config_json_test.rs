use asum::config::DiffReductionMode;
use asum::config::defaults;
use asum::config::schema::{
    ApiType, AuthMode, MIGRATION_GUIDE_URL, load_json_with_search, parse_and_validate_json,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_minimal_config_loads_with_current_defaults() {
    let json = r#"{
        "default_model": "openai/gpt-5.4",
        "providers": [
            {
                "slug": "openai",
                "type": "openai",
                "api_key": "sk-test-123"
            }
        ]
    }"#;

    let cfg = parse_and_validate_json(json).expect("minimal config should load");
    assert_eq!(cfg.primary.slug, "openai");
    assert_eq!(cfg.primary.api_type, ApiType::OpenAi);
    assert_eq!(cfg.primary.model, "gpt-5.4");
    assert_eq!(cfg.primary.url, "https://api.openai.com/v1");
    assert_eq!(cfg.primary.api_key.as_deref(), Some("sk-test-123"));
    assert!(cfg.fallbacks.is_empty());
    assert_eq!(cfg.max_diff_length, defaults::DEFAULT_MAX_DIFF_LENGTH);
    assert_eq!(cfg.git_extensions, defaults::default_extensions());
    assert_eq!(cfg.enable_tree_view, defaults::DEFAULT_ENABLE_TREE_VIEW);
    assert_eq!(cfg.diff_reduction_mode, DiffReductionMode::File);
    assert_eq!(cfg.max_hunks_per_file, defaults::DEFAULT_MAX_HUNKS_PER_FILE);
    assert_eq!(cfg.system_prompt, defaults::DEFAULT_SYSTEM_PROMPT);
    assert_eq!(cfg.user_prompt, defaults::DEFAULT_USER_PROMPT);
}

#[test]
fn test_parameter_inheritance_override_and_null_removal() {
    let json = r#"{
        "default_model": "inherit/m1",
        "fallback_models": ["override/m2", "cleared/m3"],
        "defaults": {
            "max_output_tokens": 4096,
            "reasoning": "medium",
            "temperature": 0.2,
            "top_p": 0.9
        },
        "providers": [
            {
                "slug": "inherit",
                "type": "openai",
                "api_key": "k1"
            },
            {
                "slug": "override",
                "type": "gemini",
                "api_key": "k2",
                "max_output_tokens": 2048,
                "reasoning": "high",
                "temperature": 0.5,
                "top_p": 0.8
            },
            {
                "slug": "cleared",
                "type": "openai",
                "api_key": "k3",
                "max_output_tokens": null,
                "reasoning": null,
                "temperature": null,
                "top_p": null
            }
        ]
    }"#;

    let cfg = parse_and_validate_json(json).expect("config should load");
    assert_eq!(cfg.primary.max_output_tokens, Some(4096));
    assert_eq!(cfg.primary.reasoning.as_deref(), Some("medium"));
    assert_eq!(cfg.primary.temperature, Some(0.2));
    assert_eq!(cfg.primary.top_p, Some(0.9));

    let overridden = &cfg.fallbacks[0];
    assert_eq!(overridden.max_output_tokens, Some(2048));
    assert_eq!(overridden.reasoning.as_deref(), Some("high"));
    assert_eq!(overridden.temperature, Some(0.5));
    assert_eq!(overridden.top_p, Some(0.8));

    let cleared = &cfg.fallbacks[1];
    assert_eq!(cleared.max_output_tokens, None);
    assert_eq!(cleared.reasoning, None);
    assert_eq!(cleared.temperature, None);
    assert_eq!(cleared.top_p, None);
}

#[test]
fn test_model_reference_splits_at_first_slash() {
    let json = r#"{
        "default_model": "groq/openai/gpt-oss-120b",
        "providers": [
            {
                "slug": "groq",
                "type": "openai",
                "url": "https://api.groq.com/openai/v1",
                "api_key": "gsk-test"
            }
        ]
    }"#;

    let cfg = parse_and_validate_json(json).expect("config should load");
    assert_eq!(cfg.primary.slug, "groq");
    assert_eq!(cfg.primary.model, "openai/gpt-oss-120b");
    assert_eq!(cfg.primary.display_name(), "groq/openai/gpt-oss-120b");
}

#[test]
fn test_validation_errors_name_the_problem() {
    let cases = [
        (
            "unknown key",
            r#"{"default_model":"a/b","bogus":1,"providers":[{"slug":"a","type":"openai","api_key":"k"}]}"#,
            "unknown field `bogus`",
        ),
        (
            "unknown type",
            r#"{"default_model":"a/b","providers":[{"slug":"a","type":"ollama","api_key":"k"}]}"#,
            "unknown variant `ollama`",
        ),
        (
            "duplicate slug",
            r#"{"default_model":"a/b","providers":[{"slug":"a","type":"openai","api_key":"k"},{"slug":"a","type":"gemini","api_key":"k"}]}"#,
            "Duplicate provider slug 'a'",
        ),
        (
            "slug with slash",
            r#"{"default_model":"a/b","providers":[{"slug":"a/x","type":"openai","api_key":"k"}]}"#,
            "must not contain '/'",
        ),
        (
            "unknown slug in default_model",
            r#"{"default_model":"missing/m","providers":[{"slug":"a","type":"openai","api_key":"k"}]}"#,
            "unknown provider slug 'missing'",
        ),
        (
            "unknown slug in fallback_models",
            r#"{"default_model":"a/m","fallback_models":["nope/m"],"providers":[{"slug":"a","type":"openai","api_key":"k"}]}"#,
            "unknown provider slug 'nope'",
        ),
        (
            "reference without slash",
            r#"{"default_model":"noslash","providers":[{"slug":"a","type":"openai","api_key":"k"}]}"#,
            "expected 'slug/model'",
        ),
        (
            "reference with empty model",
            r#"{"default_model":"a/","providers":[{"slug":"a","type":"openai","api_key":"k"}]}"#,
            "non-empty",
        ),
    ];

    for (name, json, expected) in cases {
        let err = parse_and_validate_json(json).expect_err(&format!("case '{name}' should fail"));
        let msg = format!("{err:#}");
        assert!(
            msg.contains(expected),
            "case '{name}' error '{msg}' did not contain '{expected}'"
        );
    }
}

#[test]
fn test_missing_api_key_rules() {
    // Missing key fails for a referenced provider
    let missing_referenced = r#"{
        "default_model": "openai/gpt-5.4",
        "providers": [{"slug": "openai", "type": "openai", "api_key": ""}]
    }"#;
    let err = parse_and_validate_json(missing_referenced).unwrap_err();
    assert!(err.to_string().contains("api_key"));
    assert!(err.to_string().contains("openai"));

    // Missing key passes for an unreferenced provider
    let missing_unreferenced = r#"{
        "default_model": "openai/gpt-5.4",
        "providers": [
            {"slug": "openai", "type": "openai", "api_key": "sk-ok"},
            {"slug": "unused", "type": "gemini"}
        ]
    }"#;
    assert!(parse_and_validate_json(missing_unreferenced).is_ok());

    // Custom openai URL without a key passes (e.g., Ollama)
    let custom_openai = r#"{
        "default_model": "ollama/llama3.2",
        "providers": [
            {"slug": "ollama", "type": "openai", "url": "http://localhost:11434/v1"}
        ]
    }"#;
    let cfg = parse_and_validate_json(custom_openai).expect("custom openai url needs no key");
    assert_eq!(cfg.primary.api_key, None);
    assert_eq!(cfg.primary.url, "http://localhost:11434/v1");
}

#[test]
fn test_invalid_url_fails_without_echoing_the_value() {
    for url in [
        "localhost:11434/v1",
        "ftp://host/v1",
        "not a url?key=url-secret",
    ] {
        let json = format!(
            r#"{{"default_model":"a/m","providers":[{{"slug":"a","type":"openai","url":"{url}"}}]}}"#
        );
        let msg = format!("{:#}", parse_and_validate_json(&json).unwrap_err());
        assert!(
            msg.contains("Provider 'a'") && msg.contains("'url'"),
            "{msg}"
        );
        assert!(!msg.contains("url-secret"), "{msg}");
    }
}

#[test]
fn test_gcloud_auth_validation() {
    let gcloud_openai = r#"{
        "default_model": "o/m",
        "providers": [{"slug": "o", "type": "openai", "url": "https://example.com/v1", "auth": "gcloud"}]
    }"#;
    assert!(
        parse_and_validate_json(gcloud_openai)
            .unwrap_err()
            .to_string()
            .contains("type: gemini")
    );

    let gcloud_claude = r#"{
        "default_model": "c/m",
        "providers": [{"slug": "c", "type": "claude", "url": "https://example.com/v1", "auth": "gcloud"}]
    }"#;
    assert!(
        parse_and_validate_json(gcloud_claude)
            .unwrap_err()
            .to_string()
            .contains("type: gemini")
    );

    let gcloud_no_url = r#"{
        "default_model": "v/m",
        "providers": [{"slug": "v", "type": "gemini", "auth": "gcloud"}]
    }"#;
    assert!(
        parse_and_validate_json(gcloud_no_url)
            .unwrap_err()
            .to_string()
            .contains("url")
    );

    let gcloud_valid = r#"{
        "default_model": "vertex/gemini-2.5-flash",
        "providers": [{
            "slug": "vertex",
            "type": "gemini",
            "auth": "gcloud",
            "url": "https://us-central1-aiplatform.googleapis.com/v1/projects/p/locations/us-central1/publishers/google"
        }]
    }"#;
    let cfg = parse_and_validate_json(gcloud_valid).expect("valid gcloud gemini config");
    assert_eq!(cfg.primary.auth, Some(AuthMode::Gcloud));
    assert_eq!(cfg.primary.api_key, None);
}

#[test]
fn test_gcloud_auth_rejects_urls_outside_google_apis() {
    for url in [
        "https://attacker.example/v1",
        "https://aiplatform.googleapis.com.attacker.example/v1",
        "https://notgoogleapis.com/v1",
        "https://aiplatform.googleapis.com@attacker.example/v1",
        "http://aiplatform.googleapis.com/v1",
    ] {
        let json = format!(
            r#"{{"default_model":"v/m","providers":[{{"slug":"v","type":"gemini","auth":"gcloud","url":"{url}"}}]}}"#
        );
        let msg = match parse_and_validate_json(&json) {
            Ok(_) => panic!("'{url}' must not receive the gcloud token"),
            Err(e) => e.to_string(),
        };
        assert!(
            msg.contains("Provider 'v'") && msg.contains("googleapis.com"),
            "{msg}"
        );
    }

    let global = r#"{
        "default_model": "v/m",
        "providers": [{
            "slug": "v",
            "type": "gemini",
            "auth": "gcloud",
            "url": "https://aiplatform.googleapis.com/v1/projects/p/locations/global/publishers/google"
        }]
    }"#;
    assert!(parse_and_validate_json(global).is_ok());
}

#[test]
fn test_malformed_secret_fields_fail_without_echoing_the_value() {
    for field in [
        r#""auth": "SECRET-1234""#,
        r#""headers": "Authorization: Bearer SECRET-1234""#,
        r#""api_key": 1234"#,
    ] {
        let json = format!(
            r#"{{"default_model":"a/m","providers":[{{"slug":"a","type":"openai",{field}}}]}}"#
        );
        let msg = format!("{:#}", parse_and_validate_json(&json).unwrap_err());
        assert!(!msg.contains("1234"), "{msg}");
        assert!(msg.contains("'api_key', 'auth', or 'headers'"), "{msg}");
    }
}

#[test]
fn test_claude_max_output_tokens_default_and_null_error() {
    let claude_null = r#"{
        "default_model": "claude/claude-sonnet-4-6",
        "providers": [{
            "slug": "claude",
            "type": "claude",
            "api_key": "sk-ant-1",
            "max_output_tokens": null
        }]
    }"#;
    let err = parse_and_validate_json(claude_null).unwrap_err();
    assert!(err.to_string().contains("max_output_tokens"));

    let claude_default = r#"{
        "default_model": "claude/claude-sonnet-4-6",
        "providers": [{
            "slug": "claude",
            "type": "claude",
            "api_key": "sk-ant-1"
        }]
    }"#;
    let cfg = parse_and_validate_json(claude_default).expect("claude default max_output_tokens");
    assert_eq!(cfg.primary.max_output_tokens, Some(8192));
}

#[test]
fn test_local_file_wins_over_global_and_legacy_toml_error() {
    let local_dir = tempdir().unwrap();
    let home_dir = tempdir().unwrap();
    let global_dir = home_dir.path().join(".asum");
    fs::create_dir_all(&global_dir).unwrap();

    // Only legacy asum.toml exists
    fs::write(local_dir.path().join("asum.toml"), "[general]\n").unwrap();
    let err = load_json_with_search(Some(local_dir.path()), Some(home_dir.path())).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("asum.toml"),
        "error should name found file: {msg}"
    );
    assert!(
        msg.contains(MIGRATION_GUIDE_URL),
        "error should link migration guide: {msg}"
    );

    // Global asum.json loads when local asum.toml exists (and ignores local toml)
    let global_json = r#"{
        "default_model": "g/model-global",
        "providers": [{"slug": "g", "type": "openai", "api_key": "k-global"}]
    }"#;
    fs::write(global_dir.join("asum.json"), global_json).unwrap();
    let (cfg, path) = load_json_with_search(Some(local_dir.path()), Some(home_dir.path())).unwrap();
    assert_eq!(cfg.primary.model, "model-global");
    assert_eq!(path, global_dir.join("asum.json"));

    // Local asum.json wins over global asum.json
    let local_json = r#"{
        "default_model": "l/model-local",
        "providers": [{"slug": "l", "type": "openai", "api_key": "k-local"}]
    }"#;
    fs::write(local_dir.path().join("asum.json"), local_json).unwrap();
    let (cfg, path) = load_json_with_search(Some(local_dir.path()), Some(home_dir.path())).unwrap();
    assert_eq!(cfg.primary.model, "model-local");
    assert_eq!(path, local_dir.path().join("asum.json"));
}

#[test]
fn test_debug_output_redacts_api_key_and_headers() {
    let json = r#"{
        "default_model": "openai/gpt-5.4",
        "providers": [{
            "slug": "openai",
            "type": "openai",
            "api_key": "sk-super-secret-key-value",
            "headers": {"X-Custom-Token": "header-secret-value"}
        }]
    }"#;

    let cfg = parse_and_validate_json(json).unwrap();
    let debug_str = format!("{cfg:?}");
    assert!(!debug_str.contains("sk-super-secret-key-value"));
    assert!(!debug_str.contains("header-secret-value"));
    assert!(debug_str.contains("[REDACTED]"));
}

#[test]
fn test_asum_json_example_loads_without_error() {
    let example_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("asum.json.example");
    let raw_text = fs::read_to_string(&example_path).expect("asum.json.example should be readable");
    let cfg = parse_and_validate_json(&raw_text)
        .expect("asum.json.example should be a valid configuration");

    assert_eq!(cfg.primary.display_name(), "gemini/gemini-3.5-flash-lite");
    let fallback_names: Vec<String> = cfg.fallbacks.iter().map(|m| m.display_name()).collect();
    assert_eq!(
        fallback_names,
        vec!["openai/gpt-6-luna", "claude/claude-haiku-5-5"]
    );

    // Claude Haiku 5.5 rejects custom sampling parameters, Vertex AI ignores them,
    // and gpt-6-luna accepts them only with reasoning off.
    for model in std::iter::once(&cfg.primary).chain(cfg.fallbacks.iter()) {
        assert_eq!(model.reasoning.as_deref(), Some("low"));
        assert_eq!(model.temperature, None);
        assert_eq!(model.top_p, None);
    }

    // Parse raw JSON because unreferenced providers such as vertex are omitted from resolved config.
    let raw_json: serde_json::Value =
        serde_json::from_str(&raw_text).expect("asum.json.example should be valid JSON");
    let slugs: Vec<&str> = raw_json["providers"]
        .as_array()
        .expect("providers should be an array")
        .iter()
        .map(|p| p["slug"].as_str().expect("provider slug should be string"))
        .collect();
    assert_eq!(slugs, vec!["gemini", "vertex", "openai", "claude"]);
    assert!(!raw_text.contains("us-central1"));
    assert!(!raw_text.contains("temperature"));
    assert!(!raw_text.contains("top_p"));
}
