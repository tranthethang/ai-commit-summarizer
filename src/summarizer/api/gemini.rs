//! Gemini and Vertex AI `generateContent` API client.

use crate::config::schema::AuthMode;
use crate::summarizer::Summarizer;
use crate::summarizer::api::{ApiContext, build_headers, deep_merge, join_url, post_json};
use crate::summarizer::helpers::{
    clean_ai_response, generate_prompt, log_verbose_prompt, try_build_http_client,
};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use serde_json::{Map, Value, json};
use std::process::Command;

/// Function type supplying a bearer token for `auth: gcloud`.
pub type TokenProvider = Box<dyn Fn() -> Result<String> + Send + Sync>;

fn gcloud_access_token() -> Result<String> {
    let output = Command::new("gcloud")
        .args(["auth", "print-access-token"])
        .output()
        .context("Failed to execute gcloud auth print-access-token. Is gcloud installed?")?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("gcloud failed to get access token: {}", stderr.trim());
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Client for endpoints implementing the Gemini `generateContent` protocol.
pub struct GeminiClient {
    ctx: ApiContext,
    client: reqwest::Client,
    token_provider: TokenProvider,
}

impl GeminiClient {
    /// Creates a new `GeminiClient` using `gcloud auth print-access-token` for `auth: gcloud`.
    pub fn new(ctx: ApiContext) -> Result<Self> {
        Self::with_token_provider(ctx, Box::new(gcloud_access_token))
    }

    /// Creates a `GeminiClient` with a custom token source (used by tests to avoid invoking `gcloud`).
    pub fn with_token_provider(ctx: ApiContext, token_provider: TokenProvider) -> Result<Self> {
        let client = try_build_http_client()?;
        Ok(Self {
            ctx,
            client,
            token_provider,
        })
    }

    /// Returns the full `generateContent` endpoint URL.
    pub fn endpoint_url(&self) -> String {
        join_url(
            &self.ctx.model.url,
            &format!("/models/{}:generateContent", self.ctx.model.model),
        )
    }

    /// Builds the JSON request body for the given git diff, merging `extra_body` last.
    pub fn build_request_body(&self, diff: &str) -> Value {
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        let mut body = Map::new();
        body.insert(
            "system_instruction".to_string(),
            json!({ "parts": [{ "text": self.ctx.system_prompt }] }),
        );
        body.insert(
            "contents".to_string(),
            json!([{ "role": "user", "parts": [{ "text": user_prompt }] }]),
        );

        let mut gen_cfg = Map::new();
        if let Some(temperature) = self.ctx.model.temperature {
            gen_cfg.insert("temperature".to_string(), json!(temperature));
        }
        if let Some(top_p) = self.ctx.model.top_p {
            gen_cfg.insert("topP".to_string(), json!(top_p));
        }
        if let Some(limit) = self.ctx.model.max_output_tokens {
            gen_cfg.insert("maxOutputTokens".to_string(), json!(limit));
        }
        if let Some(reasoning) = &self.ctx.model.reasoning {
            gen_cfg.insert(
                "thinkingConfig".to_string(),
                json!({ "thinkingLevel": reasoning }),
            );
        }
        if !gen_cfg.is_empty() {
            body.insert("generationConfig".to_string(), Value::Object(gen_cfg));
        }

        let mut value = Value::Object(body);
        if let Some(extra) = &self.ctx.model.extra_body {
            deep_merge(&mut value, extra);
        }
        value
    }

    fn parse_response(&self, body: &str) -> Result<String> {
        let label = self.ctx.label();
        let parsed: Value = serde_json::from_str(body)
            .with_context(|| format!("{label}: failed to parse JSON response"))?;

        let candidate = parsed
            .get("candidates")
            .and_then(|c| c.get(0))
            .ok_or_else(|| anyhow::anyhow!("{label}: response missing candidates[0]"))?;

        if let Some(reason) = candidate.get("finishReason").and_then(Value::as_str)
            && reason != "STOP"
        {
            if reason == "MAX_TOKENS" {
                bail!(
                    "{label}: response truncated (finishReason: MAX_TOKENS); increase max_output_tokens"
                );
            }
            bail!("{label}: response stopped with finishReason '{reason}'");
        }

        let parts = candidate
            .get("content")
            .and_then(|c| c.get("parts"))
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow::anyhow!("{label}: response missing content.parts"))?;

        let text: String = parts
            .iter()
            .filter(|part| part.get("thought").and_then(Value::as_bool) != Some(true))
            .filter_map(|part| part.get("text").and_then(Value::as_str))
            .collect();

        clean_ai_response(text.trim()).map_err(|e| anyhow::anyhow!("{label}: {e}"))
    }
}

#[async_trait]
impl Summarizer for GeminiClient {
    async fn summarize(&self, diff: &str) -> Result<String> {
        let label = self.ctx.label();
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        if self.ctx.verbose {
            log_verbose_prompt(&self.ctx.system_prompt, &user_prompt);
        }

        let mut default_headers = Vec::new();
        if self.ctx.model.auth == Some(AuthMode::Gcloud) {
            let token = (self.token_provider)()
                .with_context(|| format!("{label}: failed to obtain gcloud access token"))?;
            let token = token.trim();
            if token.is_empty() {
                bail!("{label}: gcloud access token is empty");
            }
            default_headers.push(("Authorization", format!("Bearer {token}")));
        } else if let Some(api_key) = &self.ctx.model.api_key {
            default_headers.push(("x-goog-api-key", api_key.clone()));
        }

        let headers = build_headers(&default_headers, &self.ctx.model.headers, &label)?;
        let body = self.build_request_body(diff);
        let url = self.endpoint_url();

        let response_text = post_json(
            &self.client,
            &url,
            &headers,
            &body,
            &label,
            self.ctx.verbose,
            self.ctx.retry_base_delay,
        )
        .await?;

        self.parse_response(&response_text)
    }
}
