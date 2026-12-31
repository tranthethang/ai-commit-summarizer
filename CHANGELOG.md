# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- crates.io package metadata. The package is named `ai-commit-summarizer`; the binary and library names remain `asum`.
- Config-driven LLM provider architecture in `asum.json` supporting three wire protocols (`openai`, `gemini`, and `claude`) without hardcoded provider code.
- Real-API smoke test suite (`tests/smoke_real_api_test.rs`), runner script (`bin/smoke.sh`), and `make smoke` target to verify `asum.json.example` against live provider endpoints.
- Anthropic Claude Messages API support (`type: "claude"`).
- Per-provider parameter inheritance, overrides, `null` removal, custom `headers`, and recursive `extra_body` merging.
- Migration guide at `docs/migrating-from-toml.md` and updated `asum.json.example`.
- CI workflow targeting GitHub Actions to automatically build, lint, and test the codebase.
- CONTRIBUTING.md outlining development guidelines and code conventions.
- Support for CLI argument parsing and validation using the clap crate.
- Enum representation for DiffReductionMode config field to enforce type-safety.
- Timeout limits (120s) for outbound HTTP request clients to avoid infinite hangs.

### Changed
- Releases now use `X.M.Z` versions and start manually from the Release workflow, which publishes to crates.io and GitHub Releases. The rolling `latest` tag is no longer updated.
- Refreshed `asum.json.example` to a four-provider starter (`gemini`, `vertex`, `openai`, `claude`) using `gemini/gemini-3.5-flash-lite` as default with `openai/gpt-6-luna` and `claude/claude-haiku-5-5` fallbacks, `max_output_tokens: 8192`, `reasoning: "low"`, no `temperature` or `top_p`, and the Vertex AI `global` endpoint.
- **BREAKING**: Replaced `asum.toml` with `asum.json` and removed the `toml` dependency. Legacy `asum.toml` files now fail with an error linking to `docs/migrating-from-toml.md`.
- **BREAKING**: Removed hardcoded provider implementations (Groq, Mistral, GitHub Models, Ollama native API, and static Vertex AI `access_token`). All providers are now configured via `providers[]` entries using `openai`, `gemini`, or `claude` API types.
- Upgraded Minimum Supported Rust Version (MSRV) from 1.85 to 1.101.
- Unified HTTP 429 retry logic (3 retries at 2s, 4s, and 8s backoff) across all three API clients.
- Logged loaded config path, active `slug/model`, and target URL host at info level without exposing API keys.

### Fixed
- Load OS native TLS root certificates alongside bundled webpki roots (`reqwest` 0.12 with `rustls-tls-native-roots` and `rustls-tls-webpki-roots`) so HTTPS proxies signed by local or corporate CAs in the system trust store work.
- Always exclude `asum.json` and `asum.toml` at any directory depth from staged git diffs, even when user `extensions` include them.
- Restrict `auth: "gcloud"` to `https://` URLs on `googleapis.com`, so a config file cannot send the Google Cloud token to another host.
- Hide the value in the error when `api_key`, `auth`, or `headers` is malformed.
- Treat Mistral `model_length` and `error`, and Claude `model_context_window_exceeded`, as failures so that fallback runs.
- Include the primary provider error first in combined fallback error messages.
- Fixed typo in installation script.
- Added exit status checks on git command invocations.
- Refactored tests mutating global environment variables to prevent race conditions.
