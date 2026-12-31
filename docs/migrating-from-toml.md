# Migrating from `asum.toml` to `asum.json`

`asum` now uses `asum.json` instead of `asum.toml`. Any endpoint speaking the `openai`, `gemini`, or `claude` API protocol works through configuration alone, without hardcoded provider code.

## Search Paths

`asum` searches in the same order as before, with the `.json` extension:

1. `./asum.json` (project-local)
2. `~/.asum/asum.json` (global)

If only `asum.toml` exists, `asum` exits with an error linking to this guide. If a global `~/.asum/asum.json` exists alongside a local `asum.toml`, `asum` uses the global JSON file and logs a warning that the local TOML file is ignored.

## Key Mapping

| Old `asum.toml` Key | New `asum.json` Key | Notes |
| --- | --- | --- |
| `[general].active_provider` + `[<provider>].model` | `default_model` | Combined as `"slug/model"` (split at the first `/`). |
| `[general].fallbacks` | `fallback_models` | Ordered array of `"slug/model"` strings. |
| `[general].max_diff_length` | `diff.max_length` | Optional. Defaults to `36000`. |
| `[general].git_extensions` | `diff.extensions` | Optional. Defaults to common source/config extensions. |
| `[general].enable_tree_view` | `diff.tree_view` | Optional. Defaults to `true`. |
| `[general].diff_reduction_mode` | `diff.reduction_mode` | Optional. `"file"` (default) or `"hunk"`. |
| `[general].max_hunks_per_file` | `diff.max_hunks_per_file` | Optional. Defaults to `3`. |
| `[prompts].system_prompt` | `prompts.system` | Optional. |
| `[prompts].user_prompt` | `prompts.user` | Optional. Must contain `{{diff}}`. |
| `[ai_params].num_predict` | `defaults.max_output_tokens` | Can be overridden or set to `null` per provider. |
| `[ai_params].temperature` | `defaults.temperature` | Can be overridden or set to `null` per provider. |
| `[ai_params].top_p` | `defaults.top_p` | Can be overridden or set to `null` per provider. |
| `[<provider>].api_key` | `providers[].api_key` | Required only for referenced providers (optional for `auth: "gcloud"` and custom `openai` URLs). |
| `[<provider>].url` | `providers[].url` | Now always a **base URL**; see URL Changes below. |
| `[vertexai].project_id`, `location` | `providers[].url` | Folded into the Vertex AI base URL with `type: "gemini"` and `auth: "gcloud"`. |
| `[vertexai].access_token` | Removed | Static `access_token` is dropped. Authenticate via `gcloud` (`auth: "gcloud"`). |

## Sampling Parameters

The old OpenAI provider dropped `temperature` and `top_p` for reasoning models by name. `asum` no longer checks model names and sends what you configure. Set both to `null` on a provider whose model rejects them, such as OpenAI reasoning models and Claude models. See the [OpenAI](./providers/openai.md) and [Claude](./providers/anthropic-claude.md) guides.

## URL Changes

`url` is now always a base URL. `asum` appends the endpoint path automatically (`/chat/completions`, `/models/{model}:generateContent`, or `/messages`).

- **OpenAI-compatible providers** (OpenAI, Groq, Mistral): remove `/chat/completions` from `url`.
  - Groq: `https://api.groq.com/openai/v1`
  - Mistral: `https://api.mistral.ai/v1`
- **GitHub Models**: GitHub [retired the service on July 30, 2026](https://github.blog/changelog/2026-07-30-github-models-is-now-retired/). Move `[github]` to another provider.
- **Custom Gemini URL**: include `/v1beta` in the base URL (for example, `https://your-proxy.example.com/v1beta`). The default base URL is `https://generativelanguage.googleapis.com/v1beta`.
- **Ollama**: switch to `"type": "openai"` with `"url": "http://localhost:11434/v1"`. Ollama's native `/api/chat` and `/api/generate` endpoints are no longer used.
- **Vertex AI**: use `"type": "gemini"`, `"auth": "gcloud"`, and move `project_id` and `location` into `url`:
  - Regional: `https://<location>-aiplatform.googleapis.com/v1/projects/<project_id>/locations/<location>/publishers/google`
  - Global: `https://aiplatform.googleapis.com/v1/projects/<project_id>/locations/global/publishers/google`
  - Proxy URLs on other hosts are not supported with `auth: "gcloud"`.

## Example Before and After

### Before (`asum.toml`)

```toml
[general]
active_provider = "groq"
fallbacks = ["ollama"]
max_diff_length = 36000

[ai_params]
num_predict = 4096
temperature = 0.1
top_p = 0.9

[groq]
api_key = "gsk_..."
model = "openai/gpt-oss-120b"

[ollama]
model = "qwen2.5-coder:3b"
url = "http://localhost:11434/api/chat"
```

### After (`asum.json`)

```json
{
  "default_model": "groq/openai/gpt-oss-120b",
  "fallback_models": ["ollama/qwen2.5-coder:3b"],
  "defaults": {
    "max_output_tokens": 4096,
    "temperature": 0.1,
    "top_p": 0.9
  },
  "providers": [
    {
      "slug": "groq",
      "type": "openai",
      "url": "https://api.groq.com/openai/v1",
      "api_key": "gsk_..."
    },
    {
      "slug": "ollama",
      "type": "openai",
      "url": "http://localhost:11434/v1"
    }
  ]
}
```

Run `asum verify` after creating `asum.json` to validate the schema and provider references.
