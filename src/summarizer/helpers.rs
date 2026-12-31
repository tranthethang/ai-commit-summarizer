//! Shared HTTP, prompt, and response helper utilities for summarizer clients.

use std::time::Duration;

/// Creates a new HTTP client with a 120-second timeout, returning an error on failure.
pub fn try_build_http_client() -> anyhow::Result<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| anyhow::anyhow!("Failed to build HTTP client: {e}"))
}

/// Injects the git diff into the provided prompt template.
/// Replaces the `{{diff}}` placeholder with the actual diff content.
pub fn generate_prompt(prompt_template: &str, diff: &str) -> String {
    prompt_template.replace("{{diff}}", diff)
}

/// Cleans the raw AI response by removing empty lines and
/// lines that echo input diff instructions.
pub fn clean_ai_response(raw: &str) -> anyhow::Result<String> {
    let cleaned = raw
        .lines()
        .map(|l| l.trim())
        .filter(|l| {
            !l.is_empty()
                && !l.to_lowercase().contains("diff to analyze")
                && !l.to_lowercase().contains("input diff")
        })
        .collect::<Vec<_>>()
        .join("\n");

    if cleaned.is_empty() {
        anyhow::bail!("AI generated an empty or invalid message.");
    }

    Ok(cleaned)
}

/// Logs the system and user prompts in verbose mode.
pub fn log_verbose_prompt(system_prompt: &str, user_prompt: &str) {
    eprintln!("================ PROMPT ================");
    eprintln!("*** System Prompt ***\n{}", system_prompt);
    eprintln!("*** User Prompt ***\n{}", user_prompt);
    eprintln!("========================================");
}

/// Logs the raw API response JSON in verbose mode.
pub fn log_verbose_response(body: &str) {
    eprintln!("================ RESPONSE JSON ================");
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(body) {
        if let Ok(pretty) = serde_json::to_string_pretty(&parsed) {
            eprintln!("{}", pretty);
        } else {
            eprintln!("{}", body);
        }
    } else {
        eprintln!("{}", body);
    }
    eprintln!("===============================================");
}

/// Checks if the response status is successful, returning a detailed error if not.
pub async fn check_response_status(
    response: reqwest::Response,
    provider_name: &str,
) -> anyhow::Result<reqwest::Response> {
    if !response.status().is_success() {
        let status = response.status();
        let error_text = response
            .text()
            .await
            .unwrap_or_else(|_| "Unknown error".to_string());
        anyhow::bail!(
            "{} returned error: {} - {}",
            provider_name,
            status,
            error_text
        );
    }
    Ok(response)
}
