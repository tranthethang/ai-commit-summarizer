//! OpenAI-compatible Chat Completions API client.

use crate::summarizer::Summarizer;
use crate::summarizer::api::{
    ApiContext, build_headers, deep_merge, join_url, post_json, url_host,
};
use crate::summarizer::helpers::{
    clean_ai_response, generate_prompt, log_verbose_prompt, try_build_http_client,
};
use anyhow::{Context, Result, bail};
use async_trait::async_trait;
use serde_json::{Map, Value, json};

const OPENAI_OFFICIAL_HOST: &str = "api.openai.com";

/// Client for endpoints implementing the OpenAI Chat Completions protocol.
pub struct OpenAiClient {
    ctx: ApiContext,
    client: reqwest::Client,
}

impl OpenAiClient {
    /// Creates a new `OpenAiClient` from the shared `ApiContext`.
    pub fn new(ctx: ApiContext) -> Result<Self> {
        let client = try_build_http_client()?;
        Ok(Self { ctx, client })
    }

    /// Returns the full Chat Completions endpoint URL.
    pub fn endpoint_url(&self) -> String {
        join_url(&self.ctx.model.url, "/chat/completions")
    }

    /// Builds the JSON request body for the given git diff, merging `extra_body` last.
    pub fn build_request_body(&self, diff: &str) -> Value {
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        let mut body = Map::new();
        body.insert("model".to_string(), json!(self.ctx.model.model));
        body.insert(
            "messages".to_string(),
            json!([
                { "role": "system", "content": self.ctx.system_prompt },
                { "role": "user", "content": user_prompt }
            ]),
        );

        if let Some(limit) = self.ctx.model.max_output_tokens {
            let key = if url_host(&self.ctx.model.url).as_deref() == Some(OPENAI_OFFICIAL_HOST) {
                "max_completion_tokens"
            } else {
                "max_tokens"
            };
            body.insert(key.to_string(), json!(limit));
        }

        if let Some(reasoning) = &self.ctx.model.reasoning {
            body.insert("reasoning_effort".to_string(), json!(reasoning));
        }
        if let Some(temperature) = self.ctx.model.temperature {
            body.insert("temperature".to_string(), json!(temperature));
        }
        if let Some(top_p) = self.ctx.model.top_p {
            body.insert("top_p".to_string(), json!(top_p));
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

        let choice = parsed
            .get("choices")
            .and_then(|c| c.get(0))
            .ok_or_else(|| anyhow::anyhow!("{label}: response missing choices[0]"))?;

        if let Some(reason) = choice.get("finish_reason").and_then(Value::as_str) {
            match reason {
                "length" => bail!(
                    "{label}: response truncated (finish_reason: length); increase max_output_tokens"
                ),
                // Mistral reports a full context window and a failed generation this way
                "model_length" => bail!(
                    "{label}: response truncated (finish_reason: model_length); the context window is full, reduce diff.max_length"
                ),
                "error" => bail!("{label}: generation failed (finish_reason: error)"),
                "content_filter" => {
                    bail!("{label}: response refused (finish_reason: content_filter)")
                }
                _ => {}
            }
        }

        // Some compatible servers return a list of typed chunks when reasoning is on
        let content: String = match choice.get("message").and_then(|m| m.get("content")) {
            Some(Value::String(text)) => text.clone(),
            Some(Value::Array(chunks)) => chunks
                .iter()
                .filter(|chunk| chunk.get("type").and_then(Value::as_str) == Some("text"))
                .filter_map(|chunk| chunk.get("text").and_then(Value::as_str))
                .collect(),
            _ => String::new(),
        };

        clean_ai_response(content.trim()).map_err(|e| anyhow::anyhow!("{label}: {e}"))
    }
}

#[async_trait]
impl Summarizer for OpenAiClient {
    async fn summarize(&self, diff: &str) -> Result<String> {
        let label = self.ctx.label();
        let user_prompt = generate_prompt(&self.ctx.user_prompt, diff);
        if self.ctx.verbose {
            log_verbose_prompt(&self.ctx.system_prompt, &user_prompt);
        }

        let mut default_headers = Vec::new();
        if let Some(api_key) = &self.ctx.model.api_key {
            default_headers.push(("Authorization", format!("Bearer {api_key}")));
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
