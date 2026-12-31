# asum

> A Rust CLI that writes Conventional Commits 1.0.0 messages from staged git diffs via `asum.json`.

[![Crates.io](https://img.shields.io/crates/v/ai-commit-summarizer.svg)](https://crates.io/crates/ai-commit-summarizer)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Conventional Commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-yellowgreen.svg)](https://conventionalcommits.org)

![AI Commit Summarizer](assets/screenshot.jpg)

## Overview

Writing clear commit messages takes time, especially across multi-file diffs. You stage your code, then stall while turning raw changes into a short header and useful bullet points.

`asum` reads your staged git diff and calls the LLM provider you configure in `asum.json`. It prints a Conventional Commits 1.0.0 message. It then copies a shell-safe version to your clipboard, or commits after you confirm.

Earlier versions hardcoded providers in Rust and stored settings in `asum.toml`. Now `asum` uses `asum.json` with three protocols: `openai`, `gemini`, and `claude`. You can add compatible endpoints without editing Rust code.

### Key features

- Generates `<type>(<scope>): <description>` headers and bullet-point bodies in English.
- Connects to OpenAI, Anthropic Claude, Google Gemini, Vertex AI, Groq, Mistral AI, Ollama, and custom compatible endpoints through `asum.json`.
- Falls back across an ordered `fallback_models` list when a primary model fails or hits a context limit.
- Retries HTTP 429 responses 3 times with 2s, 4s, and 8s backoff across all three API clients.
- Excludes lock files, minified scripts, and `asum.json` or `asum.toml` at any directory depth from outgoing diffs.
- Prepends a staged-file tree view and trims large diffs with `file` or `hunk` mode. Falls back to the staged file list when no source files match.

### Who it is for

Use `asum` if you work in Git and want commit messages from hosted APIs or local servers like Ollama.

Skip `asum` if you cannot send diffs to an external API or run a local model. Skip it if you want a commit tool with no LLM step.

## Quick Start

### Prerequisites

- Git installed and initialized in your repository.
- An API key for OpenAI, Gemini, or Claude. You can also use a `gcloud` session for Vertex AI, or a local server like Ollama.
- Rust 1.101 or newer to install with Cargo or build from source. The pre-compiled binary does not need Rust.

### Installation

Install from [crates.io](https://crates.io/crates/ai-commit-summarizer) with Cargo. The package is named `ai-commit-summarizer`, and the installed command is `asum`:

```bash
cargo install ai-commit-summarizer --locked
```

To remove it, run:

```bash
cargo uninstall ai-commit-summarizer
```

<details>
<summary>Install a pre-compiled binary</summary>

If you do not have Rust, run the install script to download the latest binary for Linux x86_64 or macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/tranthethang/ai-commit-summarizer/main/bin/install.sh | bash
```

To remove `asum` and its configuration from your system, run:

```bash
curl -fsSL https://raw.githubusercontent.com/tranthethang/ai-commit-summarizer/main/bin/uninstall.sh | bash
```

</details>

<details>
<summary>Build from source</summary>

Clone the repository and build a release binary with Rust (MSRV 1.101):

```bash
git clone https://github.com/tranthethang/ai-commit-summarizer.git
cd ai-commit-summarizer
make release
sudo cp target/release/asum /usr/local/bin/
```

</details>

### Run your first example

Create `~/.asum/asum.json` (or `./asum.json` in your repository root):

```json
{
  "default_model": "gemini/gemini-3.5-flash-lite",
  "providers": [
    {
      "slug": "gemini",
      "type": "gemini",
      "api_key": "YOUR_GEMINI_API_KEY"
    }
  ]
}
```

Validate the file:

```bash
asum verify
```

Expected output:

```text
[OK] /path/to/asum.json is valid.
```

Stage a change and run `asum`:

```bash
git add .
asum
```

Expected output prints a Conventional Commits message and copies a POSIX single-quoted version to your clipboard:

```text
fix(ui): correct button alignment on mobile
```

## Usage

### Common workflows

Copy a shell-safe message and paste it after `git commit -m `:

```bash
git add .
asum
git commit -m # press Cmd+V or Ctrl+V
```

![Usage](screenshot.png)

Generate the message, confirm at the prompt, and commit in one step:

```bash
asum -f
```

Inspect the rendered prompts and raw JSON API response while debugging:

```bash
asum -v
```

### CLI options

| Command | Behavior |
| :--- | :--- |
| `asum` | Summarize staged changes, print the message, and copy a POSIX single-quoted version to the clipboard. |
| `asum -f` / `asum --force` | Prompt `Commit with this message? [Y/n]` and run `git commit` directly without copying to the clipboard. |
| `asum -v` / `asum --verbose` | Print full prompts and raw JSON responses from the provider API. |
| `asum verify` | Check `asum.json` syntax, schema, and provider references. |
| `asum --help` | Print CLI help text. |
| `asum --version` | Print the installed version. |

### Supported providers

`asum` implements three wire protocols: `openai`, `gemini`, and `claude`. Pick a guide below for a ready-to-use `asum.json` snippet:

| Provider | API type | Example model | Setup guide |
| :--- | :--- | :--- | :--- |
| Anthropic Claude | `claude` | `claude-haiku-5-5` | [anthropic-claude.md](./docs/providers/anthropic-claude.md) |
| Google Gemini | `gemini` | `gemini-3.5-flash-lite` | [google-gemini.md](./docs/providers/google-gemini.md) |
| Google Vertex AI | `gemini` (`auth: "gcloud"`) | `gemini-3.5-flash-lite` | [vertexai.md](./docs/providers/vertexai.md), [gcloud-setup.md](./docs/gcloud-setup.md) |
| Groq | `openai` | `openai/gpt-oss-120b` | [groq.md](./docs/providers/groq.md) |
| Mistral AI | `openai` | `mistral-small-latest` | [mistral.md](./docs/providers/mistral.md) |
| Ollama | `openai` | `qwen2.5-coder:3b` | [ollama.md](./docs/providers/ollama.md) |
| OpenAI | `openai` | `gpt-6-luna` | [openai.md](./docs/providers/openai.md) |

Add any other compatible server such as OpenRouter, DeepSeek, vLLM, or LM Studio directly in `asum.json`. See [docs/adding-providers.md](./docs/adding-providers.md).

### Configuration

`asum` checks two locations in order:

1. `./asum.json` in your current working directory.
2. `~/.asum/asum.json` in your home directory.

Logs go to `~/.asum/logs` as daily rolling `asum.log` files. Each run logs the loaded config path, active `slug/model`, and target URL host without exposing API keys.

Upgrading from an older config? Read [docs/migrating-from-toml.md](./docs/migrating-from-toml.md). For a four-provider starter file (`gemini`, `vertex`, `openai`, `claude`), copy [asum.json.example](./asum.json.example).

#### Schema reference

`asum` rejects unknown keys in `asum.json`.

| Key | Required | Description |
| :--- | :--- | :--- |
| `default_model` | Yes | Primary model in `"slug/model"` format. Splits at the first `/` so IDs like `groq/openai/gpt-oss-120b` work. |
| `fallback_models` | No | Ordered list of `"slug/model"` strings tried when the primary model fails. |
| `defaults` | No | Shared defaults inherited by providers: `max_output_tokens`, `reasoning`, `temperature`, `top_p`. |
| `providers` | Yes | Array of provider objects. |
| `providers[].slug` | Yes | Unique name without `/`, referenced by `default_model` and `fallback_models`. |
| `providers[].type` | Yes | Wire protocol: `"openai"`, `"gemini"`, or `"claude"`. |
| `providers[].url` | No | Base URL override. Defaults to `https://api.openai.com/v1`, `https://generativelanguage.googleapis.com/v1beta`, or `https://api.anthropic.com/v1`. |
| `providers[].api_key` | Conditional | Required unless `auth` is `"gcloud"` or `type` is `"openai"` with a custom `url` (such as Ollama). |
| `providers[].auth` | No | Set to `"gcloud"` for Vertex AI. Runs `gcloud auth print-access-token` lazily and only allows `https://` URLs on `googleapis.com`. |
| `providers[].headers` | No | Extra HTTP headers applied last, overriding defaults. |
| `providers[].extra_body` | No | JSON object deeply merged last into the request body. |
| `providers[].max_output_tokens`, `reasoning`, `temperature`, `top_p` | No | Per-provider overrides. Omit to inherit from `defaults`, or set to `null` to omit from requests. `max_output_tokens: null` is invalid for `claude`, which defaults to `8192`. |
| `diff` | No | Diff settings: `max_length` (`36000`), `extensions`, `tree_view` (`true`), `reduction_mode` (`"file"` or `"hunk"`, default `"file"`), `max_hunks_per_file` (`3`). |
| `prompts` | No | Custom `system` and `user` prompt templates. The `user` template must contain `{{diff}}`. |

#### Fallback and `extra_body` example

```json
{
  "default_model": "gemini/gemini-3.5-flash-lite",
  "fallback_models": ["openai/gpt-6-luna", "claude/claude-haiku-5-5"],
  "defaults": {
    "max_output_tokens": 8192,
    "reasoning": "low"
  },
  "providers": [
    {
      "slug": "gemini",
      "type": "gemini",
      "api_key": "YOUR_GEMINI_API_KEY",
      "extra_body": {
        "generationConfig": {
          "thinkingConfig": {
            "thinkingLevel": "low"
          }
        }
      }
    },
    {
      "slug": "openai",
      "type": "openai",
      "api_key": "YOUR_OPENAI_API_KEY"
    },
    {
      "slug": "claude",
      "type": "claude",
      "api_key": "YOUR_ANTHROPIC_API_KEY"
    }
  ]
}
```

## Project Structure

```text
ai-commit-summarizer/
├── src/
│   ├── main.rs            CLI entry point, logging, clipboard, and confirm flow
│   ├── git.rs             Git diff collection, filtering, and stdin commit helper
│   ├── payload.rs         Diff reduction, tree view, and prompt rendering
│   ├── shell.rs           POSIX single-quoting and confirmation helpers
│   ├── config/            JSON loading, schema validation, raw serde types, defaults
│   └── summarizer/        Fallback orchestration and API clients (openai, gemini, claude)
├── tests/                 Unit and integration tests
├── docs/                  Provider guides, migration guide, and release automation docs
├── bin/                   Install, uninstall, format, coverage, and smoke scripts
└── asum.json.example      Four-provider starter config (gemini, vertex, openai, claude)
```

AI agents should read [AGENTS.md](./AGENTS.md) for repository rules, test layout, and file-length limits.

## Development

Build, test, format, and measure coverage with `make`:

```bash
# Build debug or release binary
make build
make release

# Run tests (or sequentially for isolated env checks)
make test
make test-sequential

# Run real-API smoke tests for providers with credentials set (not run in CI)
make smoke

# Run cargo fmt and cargo clippy
make format

# Generate HTML coverage report at ./coverage/index.html
cargo install grcov
rustup component add llvm-tools-preview
make coverage
```

Release binaries are built and published through GitHub Actions. See [docs/automation-and-releases.md](./docs/automation-and-releases.md) for details.

## Troubleshooting

| Problem | Solution |
| :--- | :--- |
| `No staged changes found.` | Stage your files with `git add` before running `asum`. |
| Legacy `asum.toml` ignored or rejected | Migrate your settings to `asum.json` using [docs/migrating-from-toml.md](./docs/migrating-from-toml.md). |
| `asum verify` rejects an unknown key | Remove unsupported fields or compare your file against [asum.json.example](./asum.json.example). |
| `auth: "gcloud"` fails validation | Use an explicit `https://` URL on `googleapis.com` and verify your local `gcloud` login with [docs/gcloud-setup.md](./docs/gcloud-setup.md). |
| Request times out or fails with HTTP 429 | Check network access and provider quota. Outbound requests time out after 120s, and HTTP 429 retries 3 times automatically. |
| Clipboard copy fails on Linux or headless shells | Run `asum -f` to confirm and commit directly, or copy the printed message from stdout. |

## Contributing and Support

- Read [CONTRIBUTING.md](./CONTRIBUTING.md) before opening a pull request.
- Check [CHANGELOG.md](./CHANGELOG.md) for recent changes and breaking updates.
- Report bugs or request features in the [GitHub issue tracker](https://github.com/tranthethang/ai-commit-summarizer/issues).

## License and Authors

`asum` uses the [MIT License](./LICENSE).

Copyright (c) 2026 Thế Thắng Trần.
