//! Shared HTTP transport, retry, header, and JSON merge utilities for API clients.

pub mod claude;
pub mod gemini;
pub mod openai;

use crate::config::schema::{ApiType, ResolvedModel};
use crate::summarizer::Summarizer;
use crate::summarizer::helpers::{check_response_status, log_verbose_response};
use anyhow::{Context, Result, bail};
use reqwest::StatusCode;
use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use serde_json::Value;
use std::collections::BTreeMap;
use std::time::Duration;
use tracing::warn;

/// Default initial backoff duration before the first HTTP 429 retry.
pub const DEFAULT_RETRY_BASE_DELAY: Duration = Duration::from_secs(2);

/// Maximum number of retries after an HTTP 429 response (waits: 1x, 2x, 4x base delay).
pub const MAX_RATE_LIMIT_RETRIES: u32 = 3;

/// Shared execution context passed to API-specific summarizer clients.
#[derive(Debug, Clone)]
pub struct ApiContext {
    pub model: ResolvedModel,
    pub system_prompt: String,
    pub user_prompt: String,
    pub verbose: bool,
    pub retry_base_delay: Duration,
}

impl ApiContext {
    /// Creates a new `ApiContext` with the standard 2-second retry base delay.
    pub fn new(
        model: ResolvedModel,
        system_prompt: String,
        user_prompt: String,
        verbose: bool,
    ) -> Self {
        Self {
            model,
            system_prompt,
            user_prompt,
            verbose,
            retry_base_delay: DEFAULT_RETRY_BASE_DELAY,
        }
    }

    /// Overrides the base retry delay (used by tests to avoid multi-second waits).
    pub fn with_retry_base_delay(mut self, delay: Duration) -> Self {
        self.retry_base_delay = delay;
        self
    }

    /// Returns the `slug/model` label used at the start of error messages.
    pub fn label(&self) -> String {
        self.model.display_name()
    }
}

/// Joins a base URL and an endpoint path without producing a double `/`.
pub fn join_url(base: &str, path: &str) -> String {
    format!(
        "{}/{}",
        base.trim_end_matches('/'),
        path.trim_start_matches('/')
    )
}

/// Parses `url` and returns its lowercase host, if any.
pub fn url_host(url: &str) -> Option<String> {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|parsed| parsed.host_str().map(str::to_ascii_lowercase))
}

/// Recursively merges `extra` into `base`.
///
/// Object keys are merged recursively; any non-object value replaces the existing value.
pub fn deep_merge(base: &mut Value, extra: &Value) {
    match (base, extra) {
        (Value::Object(base_map), Value::Object(extra_map)) => {
            for (key, value) in extra_map {
                match base_map.get_mut(key) {
                    Some(existing) => deep_merge(existing, value),
                    None => {
                        base_map.insert(key.clone(), value.clone());
                    }
                }
            }
        }
        (target, value) => {
            *target = value.clone();
        }
    }
}

/// Builds request headers by applying client defaults first and configured overrides last.
pub fn build_headers(
    defaults: &[(&str, String)],
    overrides: &BTreeMap<String, String>,
    label: &str,
) -> Result<HeaderMap> {
    let mut map = HeaderMap::new();
    map.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

    for (name, value) in defaults {
        let header_name = HeaderName::from_bytes(name.as_bytes())
            .with_context(|| format!("{label}: invalid header name '{name}'"))?;
        let header_value = HeaderValue::from_str(value)
            .with_context(|| format!("{label}: invalid header value for '{name}'"))?;
        map.insert(header_name, header_value);
    }

    for (name, value) in overrides {
        let header_name = HeaderName::from_bytes(name.as_bytes())
            .with_context(|| format!("{label}: invalid configured header name '{name}'"))?;
        let header_value = HeaderValue::from_str(value)
            .with_context(|| format!("{label}: invalid configured header value for '{name}'"))?;
        map.insert(header_name, header_value);
    }

    Ok(map)
}

/// Sends a JSON POST request with HTTP 429 exponential backoff (1x, 2x, 4x base delay).
pub async fn post_json(
    client: &reqwest::Client,
    url: &str,
    headers: &HeaderMap,
    body: &Value,
    label: &str,
    verbose: bool,
    retry_base_delay: Duration,
) -> Result<String> {
    let mut delay = retry_base_delay;
    let mut attempts = 0_u32;

    loop {
        let response = client
            .post(url)
            .headers(headers.clone())
            .json(body)
            .send()
            .await
            // The configured URL can hold credentials, so keep it out of the error
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("{label}: HTTP request failed"))?;

        if response.status() == StatusCode::TOO_MANY_REQUESTS {
            if attempts >= MAX_RATE_LIMIT_RETRIES {
                let err_body = response.text().await.unwrap_or_default();
                bail!(
                    "{label}: rate limited (429) after {MAX_RATE_LIMIT_RETRIES} retries: {err_body}"
                );
            }
            attempts += 1;
            warn!(
                "{label}: rate limited (429), retrying in {:?} ({attempts}/{MAX_RATE_LIMIT_RETRIES})...",
                delay
            );
            tokio::time::sleep(delay).await;
            delay = delay.saturating_mul(2);
            continue;
        }

        let response = check_response_status(response, label).await?;
        let text = response
            .text()
            .await
            .map_err(reqwest::Error::without_url)
            .with_context(|| format!("{label}: failed to read response body"))?;
        if verbose {
            log_verbose_response(&text);
        }
        return Ok(text);
    }
}

/// Builds the concrete `Summarizer` client for `ctx.model.api_type`.
pub fn build_client(ctx: ApiContext) -> Result<Box<dyn Summarizer>> {
    match ctx.model.api_type {
        ApiType::OpenAi => Ok(Box::new(openai::OpenAiClient::new(ctx)?)),
        ApiType::Gemini => Ok(Box::new(gemini::GeminiClient::new(ctx)?)),
        ApiType::Claude => Ok(Box::new(claude::ClaudeClient::new(ctx)?)),
    }
}
