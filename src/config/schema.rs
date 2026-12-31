//! JSON configuration schema, parameter merging, and validation for `asum.json`.

use crate::config::{DiffReductionMode, defaults};
use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::fmt;

pub use crate::config::{
    ApiType, AuthMode, MIGRATION_GUIDE_URL, load_json, load_json_from_path, load_json_with_search,
};

fn deserialize_nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Option<T>>, D::Error> {
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDefaults {
    max_output_tokens: Option<u32>,
    reasoning: Option<String>,
    temperature: Option<f64>,
    top_p: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProvider {
    slug: String,
    #[serde(rename = "type")]
    api_type: ApiType,
    url: Option<String>,
    api_key: Option<String>,
    auth: Option<AuthMode>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    extra_body: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    max_output_tokens: Option<Option<u32>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    reasoning: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    temperature: Option<Option<f64>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    top_p: Option<Option<f64>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDiff {
    max_length: Option<usize>,
    extensions: Option<Vec<String>>,
    tree_view: Option<bool>,
    reduction_mode: Option<DiffReductionMode>,
    max_hunks_per_file: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPrompts {
    system: Option<String>,
    user: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfig {
    default_model: String,
    #[serde(default)]
    fallback_models: Vec<String>,
    #[serde(default)]
    defaults: RawDefaults,
    providers: Vec<RawProvider>,
    #[serde(default)]
    diff: RawDiff,
    #[serde(default)]
    prompts: RawPrompts,
}

/// A resolved model configuration ready for an API client.
#[derive(Clone, PartialEq)]
pub struct ResolvedModel {
    pub slug: String,
    pub api_type: ApiType,
    pub model: String,
    pub url: String,
    pub api_key: Option<String>,
    pub auth: Option<AuthMode>,
    pub headers: BTreeMap<String, String>,
    pub extra_body: Option<serde_json::Value>,
    pub max_output_tokens: Option<u32>,
    pub reasoning: Option<String>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
}

impl ResolvedModel {
    /// Returns the `slug/model` display identifier.
    pub fn display_name(&self) -> String {
        format!("{}/{}", self.slug, self.model)
    }
}

impl fmt::Debug for ResolvedModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let redacted_key = self.api_key.as_ref().map(|_| "[REDACTED]");
        let redacted_headers: BTreeMap<&str, &str> = self
            .headers
            .keys()
            .map(|k| (k.as_str(), "[REDACTED]"))
            .collect();
        f.debug_struct("ResolvedModel")
            .field("slug", &self.slug)
            .field("api_type", &self.api_type)
            .field("model", &self.model)
            .field("url", &self.url)
            .field("api_key", &redacted_key)
            .field("auth", &self.auth)
            .field("headers", &redacted_headers)
            .field("extra_body", &self.extra_body)
            .field("max_output_tokens", &self.max_output_tokens)
            .field("reasoning", &self.reasoning)
            .field("temperature", &self.temperature)
            .field("top_p", &self.top_p)
            .finish()
    }
}

/// Validated application configuration parsed from `asum.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct AsumConfig {
    pub primary: ResolvedModel,
    pub fallbacks: Vec<ResolvedModel>,
    pub max_diff_length: usize,
    pub git_extensions: Vec<String>,
    pub enable_tree_view: bool,
    pub diff_reduction_mode: DiffReductionMode,
    pub max_hunks_per_file: usize,
    pub system_prompt: String,
    pub user_prompt: String,
}

fn non_empty(value: Option<&str>) -> Option<String> {
    value.and_then(|s| (!s.trim().is_empty()).then(|| s.trim().to_string()))
}

fn is_http_url(url: &str) -> bool {
    reqwest::Url::parse(url)
        .is_ok_and(|parsed| matches!(parsed.scheme(), "http" | "https") && parsed.has_host())
}

fn merge_param<T: Clone>(default: &Option<T>, override_val: &Option<Option<T>>) -> Option<T> {
    match override_val {
        None => default.clone(),
        Some(None) => None,
        Some(Some(val)) => Some(val.clone()),
    }
}

fn validate_provider_structure(provider: &RawProvider) -> Result<()> {
    if provider.slug.trim().is_empty() || provider.slug.contains('/') {
        bail!(
            "Invalid provider slug '{}': 'slug' must be non-empty and must not contain '/'",
            provider.slug
        );
    }
    if let Some(url) = non_empty(provider.url.as_deref())
        && !is_http_url(&url)
    {
        // The value can hold credentials, so the message does not repeat it
        bail!(
            "Provider '{}': 'url' must be an absolute http:// or https:// URL",
            provider.slug
        );
    }
    if provider.auth == Some(AuthMode::Gcloud) {
        if provider.api_type != ApiType::Gemini {
            bail!(
                "Provider '{}': 'auth: gcloud' is only supported for 'type: gemini'",
                provider.slug
            );
        }
        if non_empty(provider.url.as_deref()).is_none() {
            bail!(
                "Provider '{}': 'auth: gcloud' requires an explicit 'url'",
                provider.slug
            );
        }
    }
    if provider.api_type == ApiType::Claude && provider.max_output_tokens == Some(None) {
        bail!(
            "Provider '{}': 'max_output_tokens' cannot be null for 'type: claude'",
            provider.slug
        );
    }
    if let Some(extra) = &provider.extra_body
        && !extra.is_object()
    {
        bail!(
            "Provider '{}': 'extra_body' must be a JSON object",
            provider.slug
        );
    }
    Ok(())
}

fn resolve_reference(
    field: &str,
    reference: &str,
    providers: &HashMap<&str, &RawProvider>,
    defaults_cfg: &RawDefaults,
) -> Result<ResolvedModel> {
    let (slug, model) = reference
        .split_once('/')
        .ok_or_else(|| anyhow!("Invalid {field} '{reference}': expected 'slug/model' format"))?;
    if slug.trim().is_empty() || model.trim().is_empty() {
        bail!("Invalid {field} '{reference}': both slug and model must be non-empty");
    }
    let provider = providers
        .get(slug)
        .ok_or_else(|| anyhow!("Invalid {field} '{reference}': unknown provider slug '{slug}'"))?;

    let custom_url = non_empty(provider.url.as_deref());
    let api_key = non_empty(provider.api_key.as_deref());
    let key_optional = provider.auth == Some(AuthMode::Gcloud)
        || (provider.api_type == ApiType::OpenAi && custom_url.is_some());
    if api_key.is_none() && !key_optional {
        bail!(
            "Provider '{}' (referenced by '{field}'): missing required 'api_key'",
            provider.slug
        );
    }

    let max_output_tokens =
        merge_param(&defaults_cfg.max_output_tokens, &provider.max_output_tokens).or_else(|| {
            (provider.api_type == ApiType::Claude)
                .then_some(defaults::DEFAULT_CLAUDE_MAX_OUTPUT_TOKENS)
        });

    Ok(ResolvedModel {
        slug: provider.slug.clone(),
        api_type: provider.api_type,
        model: model.to_string(),
        url: custom_url.unwrap_or_else(|| provider.api_type.default_base_url().to_string()),
        api_key,
        auth: provider.auth,
        headers: provider.headers.clone(),
        extra_body: provider.extra_body.clone(),
        max_output_tokens,
        reasoning: merge_param(&defaults_cfg.reasoning, &provider.reasoning),
        temperature: merge_param(&defaults_cfg.temperature, &provider.temperature),
        top_p: merge_param(&defaults_cfg.top_p, &provider.top_p),
    })
}

/// Parses and validates a JSON configuration string.
pub fn parse_and_validate_json(content: &str) -> Result<AsumConfig> {
    let raw: RawConfig =
        serde_json::from_str(content).context("Failed to parse JSON configuration")?;
    let mut by_slug: HashMap<&str, &RawProvider> = HashMap::with_capacity(raw.providers.len());
    for provider in &raw.providers {
        validate_provider_structure(provider)?;
        if by_slug.insert(provider.slug.as_str(), provider).is_some() {
            bail!("Duplicate provider slug '{}'", provider.slug);
        }
    }

    let primary = resolve_reference("default_model", &raw.default_model, &by_slug, &raw.defaults)?;
    let fallbacks = raw
        .fallback_models
        .iter()
        .map(|r| resolve_reference("fallback_models", r, &by_slug, &raw.defaults))
        .collect::<Result<Vec<_>>>()?;

    Ok(AsumConfig {
        primary,
        fallbacks,
        max_diff_length: raw
            .diff
            .max_length
            .unwrap_or(defaults::DEFAULT_MAX_DIFF_LENGTH),
        git_extensions: raw
            .diff
            .extensions
            .unwrap_or_else(defaults::default_extensions),
        enable_tree_view: raw
            .diff
            .tree_view
            .unwrap_or(defaults::DEFAULT_ENABLE_TREE_VIEW),
        diff_reduction_mode: raw
            .diff
            .reduction_mode
            .unwrap_or(defaults::DEFAULT_DIFF_REDUCTION_MODE),
        max_hunks_per_file: raw
            .diff
            .max_hunks_per_file
            .unwrap_or(defaults::DEFAULT_MAX_HUNKS_PER_FILE),
        system_prompt: raw
            .prompts
            .system
            .unwrap_or_else(|| defaults::DEFAULT_SYSTEM_PROMPT.to_string()),
        user_prompt: raw
            .prompts
            .user
            .unwrap_or_else(|| defaults::DEFAULT_USER_PROMPT.to_string()),
    })
}
