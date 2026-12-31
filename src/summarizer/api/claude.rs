//! Anthropic Claude Messages API client.

use crate::config::defaults::DEFAULT_CLAUDE_MAX_OUTPUT_TOKENS;
use crate::summarizer::Summarizer;
use crate::summarizer::api::{ApiContext, build_headers, deep_merge, join_url, post_json};
use crate::summarizer::helpers::{
    clean_ai_response, generate_prompt, log_verbose_prompt, try_build_http_client,
};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use serde_json::{Map, Value, json};

const ANTHROPIC_VERSION: &str = "2023-06-01";

/// Client for endpoints implementing the Anthropic Claude Messages protocol.
pub struct ClaudeClient {
    ctx: ApiContext,
    client: reqwest::Client,
}

impl ClaudeClient {
    /// Creates a new `ClaudeClient` from the shared `ApiContext`.
    pub fn new(ctx: ApiContext) -> Result<Self> {
        let client = try_build_http_client()?;
        Ok(Self { ctx, client })
    }

    /// Returns the full Messages endpoint URL.
    pub fn endpoint_url(&self) -> String {
        join_url(&self.ctx.model.url, "/messages")
    }

    /// Builds the JSON request body for the given git diff, merging `extra_body` last.
    pub fn build_request_body(&self, diff: &str) -> Value {
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        let max_tokens = self
            .ctx
            .model
            .max_output_tokens
            .unwrap_or(DEFAULT_CLAUDE_MAX_OUTPUT_TOKENS);

        let mut body = Map::new();
        body.insert("model".to_string(), json!(self.ctx.model.model));
        body.insert("system".to_string(), json!(self.ctx.system_prompt));
        body.insert("max_tokens".to_string(), json!(max_tokens));
        body.insert(
            "messages".to_string(),
            json!([{ "role": "user", "content": user_prompt }]),
        );

        if let Some(temperature) = self.ctx.model.temperature {
            body.insert("temperature".to_string(), json!(temperature));
        }
        if let Some(top_p) = self.ctx.model.top_p {
            body.insert("top_p".to_string(), json!(top_p));
        }
        if let Some(reasoning) = &self.ctx.model.reasoning {
            body.insert("output_config".to_string(), json!({ "effort": reasoning }));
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

        if let Some(reason) = parsed.get("stop_reason").and_then(Value::as_str) {
            match reason {
                "max_tokens" => bail!(
                    "{label}: response truncated (stop_reason: max_tokens); increase max_output_tokens"
                ),
                "model_context_window_exceeded" => bail!(
                    "{label}: response truncated (stop_reason: model_context_window_exceeded); reduce diff.max_length"
                ),
                "refusal" => bail!("{label}: response refused (stop_reason: refusal)"),
                _ => {}
            }
        }

        let blocks = parsed
            .get("content")
            .and_then(Value::as_array)
            .ok_or_else(|| anyhow::anyhow!("{label}: response missing content array"))?;

        let text: String = blocks
            .iter()
            .filter(|block| block.get("type").and_then(Value::as_str) == Some("text"))
            .filter_map(|block| block.get("text").and_then(Value::as_str))
            .collect();

        clean_ai_response(text.trim()).map_err(|e| anyhow::anyhow!("{label}: {e}"))
    }
}

#[async_trait]
impl Summarizer for ClaudeClient {
    async fn summarize(&self, diff: &str) -> Result<String> {
        let label = self.ctx.label();
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        if self.ctx.verbose {
            log_verbose_prompt(&self.ctx.system_prompt, &user_prompt);
        }

        let mut default_headers = vec![("anthropic-version", ANTHROPIC_VERSION.to_string())];
        if let Some(api_key) = &self.ctx.model.api_key {
            default_headers.push(("x-api-key", api_key.clone()));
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
