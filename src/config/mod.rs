//! Configuration management for ASUM.
//!
//! This module loads, parses, and validates application settings from
//! local (`./asum.json`) or global (`~/.asum/asum.json`) JSON files.

pub mod defaults;
mod raw;
pub mod schema;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::warn;

pub use schema::{AsumConfig, ResolvedModel, parse_and_validate_json};

/// Documentation URL shown when an old `asum.toml` is found without `asum.json`.
pub const MIGRATION_GUIDE_URL: &str =
    "https://github.com/tranthethang/ai-commit-summarizer/blob/main/docs/migrating-from-toml.md";

/// Modes for reducing diff length when it exceeds limits.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum DiffReductionMode {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "hunk")]
    Hunk,
}

/// Supported LLM API wire protocols.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum ApiType {
    #[serde(rename = "openai")]
    OpenAi,
    #[serde(rename = "gemini")]
    Gemini,
    #[serde(rename = "claude")]
    Claude,
}

impl ApiType {
    /// Returns the default base URL for this API type.
    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::OpenAi => "https://api.openai.com/v1",
            Self::Gemini => "https://generativelanguage.googleapis.com/v1beta",
            Self::Claude => "https://api.anthropic.com/v1",
        }
    }
}

/// Authentication mechanism for providers that do not use a static API key.
#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
pub enum AuthMode {
    #[serde(rename = "gcloud")]
    Gcloud,
}

/// Reads and validates a JSON configuration file at `path`.
pub fn load_json_from_path(path: &Path) -> Result<AsumConfig> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read configuration file '{}'", path.display()))?;
    schema::parse_and_validate_json(&content)
}

/// Searches `./asum.json`, then `~/.asum/asum.json`, and loads the first match.
pub fn load_json() -> Result<(AsumConfig, PathBuf)> {
    load_json_with_search(None, None)
}

/// Loads `asum.json` using custom search directories for testing without mutating process state.
pub fn load_json_with_search(
    current_dir: Option<&Path>,
    home_dir: Option<&Path>,
) -> Result<(AsumConfig, PathBuf)> {
    let base_dir = current_dir.unwrap_or_else(|| Path::new("."));
    let local_json = base_dir.join("asum.json");
    if local_json.exists() {
        let cfg = load_json_from_path(&local_json)
            .with_context(|| format!("Failed to load local config '{}'", local_json.display()))?;
        return Ok((cfg, local_json));
    }

    let home = match home_dir {
        Some(path) => path.to_path_buf(),
        None => home::home_dir().ok_or_else(|| anyhow!("Could not find home directory"))?,
    };
    let global_json = home.join(".asum").join("asum.json");
    let local_toml = base_dir.join("asum.toml");

    if global_json.exists() {
        if local_toml.exists() {
            warn!(
                "Ignoring local '{}' because '{}' is used. Migrate to asum.json: {}",
                local_toml.display(),
                global_json.display(),
                MIGRATION_GUIDE_URL
            );
        }
        let cfg = load_json_from_path(&global_json)
            .with_context(|| format!("Failed to load global config '{}'", global_json.display()))?;
        return Ok((cfg, global_json));
    }

    let global_toml = home.join(".asum").join("asum.toml");
    for old_toml in [&local_toml, &global_toml] {
        if old_toml.exists() {
            bail!(
                "Found legacy TOML config '{}', but asum now uses 'asum.json'. See the migration guide: {}",
                old_toml.display(),
                MIGRATION_GUIDE_URL
            );
        }
    }

    Err(anyhow!(
        "Configuration file 'asum.json' not found locally or in ~/.asum/asum.json"
    ))
}

impl AsumConfig {
    /// Loads configuration by searching `./asum.json`, then `~/.asum/asum.json`.
    pub fn load() -> Result<(Self, PathBuf)> {
        load_json()
    }

    /// Loads configuration with custom search paths (used for testing).
    pub fn load_with_search(
        current_dir: Option<&Path>,
        home_dir: Option<&Path>,
    ) -> Result<(Self, PathBuf)> {
        load_json_with_search(current_dir, home_dir)
    }

    /// Reads and validates a JSON configuration file from the specified path.
    pub fn load_from_path<P: AsRef<Path>>(path: P) -> Result<Self> {
        load_json_from_path(path.as_ref())
    }
}
