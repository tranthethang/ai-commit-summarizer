use crate::config::defaults;
use crate::config::{AsumConfig, DiffReductionMode, Provider, ProviderConfig};
use anyhow::{Result, anyhow};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct TomlConfig {
    pub general: GeneralConfig,
    pub prompts: Option<PromptsConfig>,
    pub ai_params: AIParamsConfig,
    pub gemini: Option<GeminiConfig>,
    pub ollama: Option<OllamaConfig>,
    pub openai: Option<OpenAIConfig>,
    pub vertexai: Option<VertexAIConfig>,
    pub groq: Option<GroqConfig>,
    pub mistral: Option<MistralConfig>,
    pub github: Option<GithubConfig>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeneralConfig {
    pub active_provider: Provider,
    pub max_diff_length: usize,
    pub git_extensions: Option<Vec<String>>,
    pub enable_tree_view: Option<bool>,
    pub diff_reduction_mode: Option<DiffReductionMode>,
    pub max_hunks_per_file: Option<usize>,
    pub fallbacks: Option<Vec<Provider>>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct PromptsConfig {
    pub system_prompt: Option<String>,
    pub user_prompt: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct AIParamsConfig {
    pub num_predict: i32,
    pub temperature: f64,
    pub top_p: f64,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GeminiConfig {
    pub api_key: String,
    pub model: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OllamaConfig {
    pub model: String,
    pub url: String,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct OpenAIConfig {
    pub api_key: String,
    pub model: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct VertexAIConfig {
    pub project_id: String,
    pub location: String,
    pub model: String,
    pub access_token: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GroqConfig {
    pub api_key: String,
    pub model: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct MistralConfig {
    pub api_key: String,
    pub model: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GithubConfig {
    pub api_key: String,
    pub model: String,
    pub url: Option<String>,
}

/// Builds a `ProviderConfig` for the given provider from the parsed TOML sections.
fn build_provider_config(provider: Provider, toml_config: &TomlConfig) -> Result<ProviderConfig> {
    match provider {
        Provider::Gemini => {
            let gemini = toml_config
                .gemini
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [gemini] configuration section"))?;
            Ok(ProviderConfig::Gemini {
                api_key: gemini.api_key.clone(),
                model: gemini.model.clone(),
                url: gemini.url.clone(),
            })
        }
        Provider::Ollama => {
            let ollama = toml_config
                .ollama
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [ollama] configuration section"))?;
            Ok(ProviderConfig::Ollama {
                model: ollama.model.clone(),
                url: ollama.url.clone(),
            })
        }
        Provider::OpenAI => {
            let openai = toml_config
                .openai
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [openai] configuration section"))?;
            Ok(ProviderConfig::OpenAI {
                api_key: openai.api_key.clone(),
                model: openai.model.clone(),
                url: openai.url.clone(),
            })
        }
        Provider::VertexAI => {
            let vertex = toml_config
                .vertexai
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [vertexai] configuration section"))?;
            Ok(ProviderConfig::VertexAI {
                project_id: vertex.project_id.clone(),
                location: vertex.location.clone(),
                model: vertex.model.clone(),
                access_token: vertex.access_token.clone(),
                url: vertex.url.clone(),
            })
        }
        Provider::Groq => {
            let groq = toml_config
                .groq
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [groq] configuration section"))?;
            Ok(ProviderConfig::Groq {
                api_key: groq.api_key.clone(),
                model: groq.model.clone(),
                url: groq.url.clone(),
            })
        }
        Provider::Mistral => {
            let mistral = toml_config
                .mistral
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [mistral] configuration section"))?;
            Ok(ProviderConfig::Mistral {
                api_key: mistral.api_key.clone(),
                model: mistral.model.clone(),
                url: mistral.url.clone(),
            })
        }
        Provider::Github => {
            let github = toml_config
                .github
                .as_ref()
                .ok_or_else(|| anyhow!("Missing [github] configuration section"))?;
            Ok(ProviderConfig::Github {
                api_key: github.api_key.clone(),
                model: github.model.clone(),
                url: github.url.clone(),
            })
        }
    }
}

pub fn load_from_toml_impl(path: &Path) -> Result<AsumConfig> {
    let content = fs::read_to_string(path)?;
    let toml_config: TomlConfig = toml::from_str(&content)?;

    let provider = build_provider_config(toml_config.general.active_provider, &toml_config)?;

    // Build fallback provider configs from the fallbacks list
    let fallbacks = match &toml_config.general.fallbacks {
        Some(fallback_providers) => {
            let mut configs = Vec::with_capacity(fallback_providers.len());
            for fb_provider in fallback_providers {
                let fb_config = build_provider_config(*fb_provider, &toml_config)?;
                configs.push(fb_config);
            }
            configs
        }
        None => Vec::new(),
    };

    Ok(AsumConfig {
        provider,
        fallbacks,
        max_diff_length: toml_config.general.max_diff_length,
        git_extensions: toml_config
            .general
            .git_extensions
            .unwrap_or_else(defaults::default_extensions),
        enable_tree_view: toml_config
            .general
            .enable_tree_view
            .unwrap_or(defaults::DEFAULT_ENABLE_TREE_VIEW),
        diff_reduction_mode: toml_config
            .general
            .diff_reduction_mode
            .unwrap_or(defaults::DEFAULT_DIFF_REDUCTION_MODE),
        max_hunks_per_file: toml_config
            .general
            .max_hunks_per_file
            .unwrap_or(defaults::DEFAULT_MAX_HUNKS_PER_FILE),
        system_prompt: toml_config
            .prompts
            .as_ref()
            .and_then(|p| p.system_prompt.clone())
            .unwrap_or_else(|| defaults::DEFAULT_SYSTEM_PROMPT.to_string()),
        user_prompt: toml_config
            .prompts
            .as_ref()
            .and_then(|p| p.user_prompt.clone())
            .unwrap_or_else(|| defaults::DEFAULT_USER_PROMPT.to_string()),
        ai_temperature: toml_config.ai_params.temperature,
        ai_top_p: toml_config.ai_params.top_p,
        ai_num_predict: toml_config.ai_params.num_predict,
    })
}
