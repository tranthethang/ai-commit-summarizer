//! Raw JSON deserialization types for `asum.json`.

use crate::config::{ApiType, AuthMode, DiffReductionMode};
use serde::Deserialize;
use std::collections::BTreeMap;

fn deserialize_nullable<'de, D: serde::Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<Option<Option<T>>, D::Error> {
    Ok(Some(Option::<T>::deserialize(deserializer)?))
}

/// Deserializes a field that can hold a secret without repeating its value on failure.
///
/// Serde type errors quote the offending value, and those errors reach stderr and the log file.
fn deserialize_secret<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned>(
    deserializer: D,
) -> std::result::Result<T, D::Error> {
    let value = serde_json::Value::deserialize(deserializer)?;
    T::deserialize(value).map_err(|_| {
        serde::de::Error::custom(
            "invalid value for 'api_key', 'auth', or 'headers' \
             (expected a string, \"gcloud\", or a map of strings; the value is hidden)",
        )
    })
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDefaults {
    pub(super) max_output_tokens: Option<u32>,
    pub(super) reasoning: Option<String>,
    pub(super) temperature: Option<f64>,
    pub(super) top_p: Option<f64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawProvider {
    pub(super) slug: String,
    #[serde(rename = "type")]
    pub(super) api_type: ApiType,
    pub(super) url: Option<String>,
    #[serde(default, deserialize_with = "deserialize_secret")]
    pub(super) api_key: Option<String>,
    #[serde(default, deserialize_with = "deserialize_secret")]
    pub(super) auth: Option<AuthMode>,
    #[serde(default, deserialize_with = "deserialize_secret")]
    pub(super) headers: BTreeMap<String, String>,
    pub(super) extra_body: Option<serde_json::Value>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    pub(super) max_output_tokens: Option<Option<u32>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    pub(super) reasoning: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    pub(super) temperature: Option<Option<f64>>,
    #[serde(default, deserialize_with = "deserialize_nullable")]
    pub(super) top_p: Option<Option<f64>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawDiff {
    pub(super) max_length: Option<usize>,
    pub(super) extensions: Option<Vec<String>>,
    pub(super) tree_view: Option<bool>,
    pub(super) reduction_mode: Option<DiffReductionMode>,
    pub(super) max_hunks_per_file: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawPrompts {
    pub(super) system: Option<String>,
    pub(super) user: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawConfig {
    pub(super) default_model: String,
    #[serde(default)]
    pub(super) fallback_models: Vec<String>,
    #[serde(default)]
    pub(super) defaults: RawDefaults,
    pub(super) providers: Vec<RawProvider>,
    #[serde(default)]
    pub(super) diff: RawDiff,
    #[serde(default)]
    pub(super) prompts: RawPrompts,
}
