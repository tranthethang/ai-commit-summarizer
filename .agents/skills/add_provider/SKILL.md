---
name: add_provider
description: Guides adding a new AI provider configuration or integrating a new API wire protocol into the asum project.
---

# Add AI Provider

Use this skill when adding a new AI provider or a new API wire protocol to `asum`.

## Decision Check

First determine whether the provider speaks an existing wire protocol:
- `openai`: OpenAI Chat Completions (`/chat/completions`)
- `gemini`: Google Gemini / Vertex AI (`generateContent`)
- `claude`: Anthropic Claude Messages (`/messages`)

If it speaks one of those protocols, **no Rust code is needed**. Add a provider entry to `asum.json.example`, add a setup guide under `docs/providers/`, and update the provider table in `README.md`.

Only write Rust code if the provider requires a new wire protocol.

## Workflow for a New API Wire Protocol

1. **Research the Protocol**: Identify the base URL, appended path, auth headers, request body schema, response parsing, truncation/refusal fields, and HTTP 429 retry behavior.
2. **Follow [adding-providers.md](file:///Users/thangtt/Documents/Github/ai-commit-summarizer/docs/adding-providers.md)**:
   - Extend `ApiType` in `src/config/mod.rs` and validation in `src/config/schema.rs`.
   - Implement the client in `src/summarizer/api/<protocol>.rs` reusing `ApiContext`, `join_url`, `deep_merge`, `build_headers`, and `post_json`.
   - Register the client in `build_client` in `src/summarizer/api/mod.rs`.
3. **Coding Standards**:
   - Keep every file under `src/` at or below 300 lines.
   - Avoid `unwrap()` / `expect()` in `src/`.
   - Never log or print API keys in errors, logs, or `Debug` output.
   - Write all code and docs in English with no emojis in Markdown.
4. **Tests**:
   - Put all tests in `tests/` only (never inside `src/`).
   - Add mock-server tests in `tests/api_<protocol>_test.rs` and schema tests in `tests/config_json_test.rs`.
   - Verify with `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test -- --test-threads=1`.
5. **Documentation**:
   - Update `asum.json.example`, `README.md`, and `docs/providers/`.
   - Avoid naming provider docs `gemini.md` or `claude.md` (use `google-gemini.md`, `anthropic-claude.md`, etc.).
