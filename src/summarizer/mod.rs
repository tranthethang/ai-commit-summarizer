//! AI summarizer module for ASUM.
//!
//! This module defines the `Summarizer` trait, API clients, and factory logic
//! for building primary and fallback summarizers from `AsumConfig`.

pub mod api;
pub mod fallback;
pub mod helpers;

use crate::config::AsumConfig;
use crate::summarizer::api::{ApiContext, build_client, url_host};
use async_trait::async_trait;
use tracing::info;

pub use helpers::{
    check_response_status, clean_ai_response, generate_prompt, log_verbose_prompt,
    log_verbose_response, try_build_http_client,
};

/// Trait defining the behavior of an AI commit summarizer.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub trait Summarizer: Send + Sync {
    /// Takes a git diff and returns a generated commit message.
    async fn summarize(&self, diff: &str) -> anyhow::Result<String>;
}

/// Builds the active `Summarizer`, wrapped in a `FallbackSummarizer` when fallbacks are configured.
pub async fn get_summarizer(
    config: AsumConfig,
    verbose: bool,
) -> anyhow::Result<Box<dyn Summarizer>> {
    let primary_name = config.primary.display_name();
    let primary_host = url_host(&config.primary.url).unwrap_or_else(|| "unknown".to_string());
    info!("Using model '{}' (host: {})", primary_name, primary_host);

    let primary_ctx = ApiContext::new(
        config.primary,
        config.system_prompt.clone(),
        config.user_prompt.clone(),
        verbose,
    );
    let primary_summarizer = build_client(primary_ctx)?;

    if config.fallbacks.is_empty() {
        return Ok(primary_summarizer);
    }

    let fallback_names: Vec<String> = config
        .fallbacks
        .iter()
        .map(|fb| fb.display_name())
        .collect();
    info!("Fallback models: {:?}", fallback_names);

    let mut fallback_summarizers = Vec::with_capacity(config.fallbacks.len());
    for fb_model in config.fallbacks {
        let fb_name = fb_model.display_name();
        let fb_ctx = ApiContext::new(
            fb_model,
            config.system_prompt.clone(),
            config.user_prompt.clone(),
            verbose,
        );
        let fb_summarizer = build_client(fb_ctx)?;
        fallback_summarizers.push(fallback::NamedSummarizer {
            name: fb_name,
            summarizer: fb_summarizer,
        });
    }

    let orchestrator = fallback::FallbackSummarizer::new(
        fallback::NamedSummarizer {
            name: primary_name,
            summarizer: primary_summarizer,
        },
        fallback_summarizers,
    );

    Ok(Box::new(orchestrator))
}
