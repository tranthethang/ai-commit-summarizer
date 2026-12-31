# Adding a New AI Provider

`asum` is config-driven. Most LLM providers work by adding a single entry to `asum.json` with no Rust code changes.

## Option 1: Add a Provider via `asum.json` (No Code Required)

If the provider exposes an endpoint compatible with one of the three supported API protocols (`openai`, `gemini`, or `claude`), add an object to the `providers` array in `asum.json` and reference it as `"slug/model"` in `default_model` or `fallback_models`.

```json
{
  "default_model": "openrouter/openai/gpt-6-luna",
  "providers": [
    {
      "slug": "openrouter",
      "type": "openai",
      "url": "https://openrouter.ai/api/v1",
      "api_key": "YOUR_OPENROUTER_API_KEY",
      "headers": {
        "HTTP-Referer": "https://github.com/your-org/your-repo",
        "X-Title": "asum"
      }
    }
  ]
}
```

Notes:
- `url` is always a base URL. `asum` appends `/chat/completions` (`openai`), `/models/{model}:generateContent` (`gemini`), or `/messages` (`claude`).
- `slug` must be unique, non-empty, and contain no `/`.
- Model references split at the first `/`, so model names containing `/` work directly.
- Use `headers` to add or override HTTP headers and `extra_body` to deep-merge provider-specific JSON fields.
- New compatible providers should get a guide under `docs/providers/`, not an entry in `asum.json.example`.
- Run `asum verify` to validate the configuration.

## Option 2: Add a New API Wire Protocol (Code Change)

Code changes are needed only when integrating a brand-new wire protocol that is incompatible with `openai`, `gemini`, and `claude`.

### 1. Extend `ApiType`

In `src/config/mod.rs`:
- Add a variant to `ApiType` with `#[serde(rename = "...")]`.
- Add its default base URL in `ApiType::default_base_url`.

In `src/config/schema.rs`:
- Add any protocol-specific structural validation in `validate_provider_structure` and `resolve_reference`.

### 2. Implement the Client

Create `src/summarizer/api/<protocol>.rs` (keeping the file under 300 lines):
- Accept `ApiContext` and build the HTTP client with `try_build_http_client()`.
- Reuse `join_url`, `deep_merge`, `build_headers`, and `post_json` from `src/summarizer/api/mod.rs` (which provides HTTP 429 exponential backoff and verbose logging).
- Merge `extra_body` last and apply configured `headers` last.
- Prefix all returned errors with `self.ctx.label()` (`slug/model`), and treat truncated, refused, or empty responses as errors so fallback runs.

### 3. Register the Client

In `src/summarizer/api/mod.rs`:
- Declare `pub mod <protocol>;`.
- Add the new match arm in `build_client(ctx)`.

### 4. Add Tests and Documentation

- Place all tests under `tests/` (never inside `src/`), using local `TcpListener` mock servers:
  - `tests/api_<protocol>_test.rs` for request structure, headers, `extra_body`, retries, and error cases.
  - `tests/config_json_test.rs` for schema validation rules.
- Update `asum.json.example`, `README.md`, and add a guide under `docs/providers/` (avoid bare `GEMINI.md` or `CLAUDE.md` filenames).
- Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test -- --test-threads=1`.
- When you change starter provider defaults or live request payloads, also run `make smoke` with the relevant provider credentials set.
