# asum (AI Commit Summarizer)

![AI Commit Summarizer](assets/screenshot.jpg)

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Conventional Commits](https://img.shields.io/badge/Conventional%20Commits-1.0.0-yellowgreen.svg)](https://conventionalcommits.org)

**asum** is a lightweight, fast CLI tool written in Rust that automatically generates professional git commit messages using AI models. It adheres to the **Conventional Commits 1.0.0** specification and works with any LLM endpoint that speaks the `openai`, `gemini`, or `claude` API protocol through `asum.json`.

---

## Quick Start: Installation & Uninstallation

### One-Command Install

Detects your OS and architecture, downloads the latest pre-compiled binary, and adds it to your path automatically:

```bash
curl -fsSL https://raw.githubusercontent.com/tranthethang/ai-commit-summarizer/main/bin/install.sh | bash
```

### One-Command Uninstall

Removes `asum` and its configurations from your system:

```bash
curl -fsSL https://raw.githubusercontent.com/tranthethang/ai-commit-summarizer/main/bin/uninstall.sh | bash
```

<details>
<summary>Build from Source (Alternative)</summary>

If you prefer building from source using Rust (MSRV 1.101):

```bash
git clone https://github.com/tranthethang/ai-commit-summarizer.git
cd ai-commit-summarizer
make release
sudo cp target/release/asum /usr/local/bin/
```

</details>

---

## Features

- **Strict Conventional Commits**: Generates standardized headers matching `<type>(<scope>): <description>` and concise bullet-point bodies.
- **Config-Driven Multi-Provider Support**: Connect to OpenAI, Anthropic Claude, Google Gemini, Google Vertex AI, Groq, Mistral AI, Ollama, or any custom compatible endpoint from `asum.json` without code changes.
- **Cross-Provider Model Fallback**: Specify an ordered `fallback_models` list across any combination of providers and API types.
- **Intelligent File List Fallback**: When staged changes contain no tracked source files (assets, binaries, or excluded files), `asum` falls back to summarizing the staged file list.
- **Diff Reduction & Tree View**: Prepends a directory tree of staged files and supports `file` or `hunk` reduction modes to stay within context limits.
- **Secret-Safe Diff Filtering**: Always excludes lock files, minified scripts, and local `asum` config files at any directory depth from the diff sent to models.
- **Clipboard & Direct Commit Integration**: Copies a POSIX single-quoted message to the clipboard for pasting after `git commit -m `, or use `-f` / `--force` to confirm and commit directly.

---

## Supported Providers & API Types

`asum` supports three wire protocols (`openai`, `gemini`, and `claude`), which cover both hosted APIs and local servers. Click a provider for a ready-to-use `asum.json` snippet:

| Provider             | API Type                    | Example Model          | Setup Guide                                                                                                 |
| :------------------- | :-------------------------- | :--------------------- | :---------------------------------------------------------------------------------------------------------- |
| **Anthropic Claude** | `claude`                    | `claude-sonnet-4-6`    | [Anthropic Claude Setup Guide](./docs/providers/anthropic-claude.md)                                        |
| **Google Gemini**    | `gemini`                    | `gemini-2.5-flash`     | [Google Gemini Setup Guide](./docs/providers/google-gemini.md)                                              |
| **Google Vertex AI** | `gemini` (`auth: "gcloud"`) | `gemini-2.5-flash`     | [Vertex AI Setup Guide](./docs/providers/vertexai.md) &middot; [gcloud Setup Guide](./docs/gcloud-setup.md) |
| **Groq**             | `openai`                    | `openai/gpt-oss-120b`  | [Groq Setup Guide](./docs/providers/groq.md)                                                                |
| **Mistral AI**       | `openai`                    | `mistral-small-latest` | [Mistral AI Setup Guide](./docs/providers/mistral.md)                                                       |
| **Ollama**           | `openai`                    | `qwen2.5-coder:3b`     | [Ollama Setup Guide](./docs/providers/ollama.md)                                                            |
| **OpenAI**           | `openai`                    | `gpt-5.4`              | [OpenAI Setup Guide](./docs/providers/openai.md)                                                            |

Any other OpenAI-, Gemini-, or Claude-compatible endpoint (such as OpenRouter, DeepSeek, vLLM, or LM Studio) can be added directly in `asum.json`. See [Adding a New AI Provider](./docs/adding-providers.md).

---

## Usage

Stage your changes and run `asum`:

```bash
# 1. Stage your changes
git add .

# 2. Generate and copy a shell-safe commit message
asum

# 3. Paste after -m (clipboard is already POSIX single-quoted)
git commit -m
# then Cmd+V / Ctrl+V
```

![Usage](./screenshot.png)

To generate and commit in one step (after a confirmation prompt):

```bash
asum -f
# or: asum --force
```

### CLI Options

- `asum` - Run the default summarization flow (print message and copy shell-safe form to clipboard).
- `asum -f` / `asum --force` - Prompt for confirmation and run `git commit` with the generated message (does not copy to clipboard).
- `asum -v` / `asum --verbose` - Print the full prompts and raw JSON response from the API.
- `asum verify` - Validate your `asum.json` syntax, schema, and provider references.
- `asum --help` - Print help information.
- `asum --version` - Print version information.

---

## Configuration

`asum` loads configuration from `asum.json`, searching in order:

1. **Local**: `./asum.json` in the current working directory.
2. **Global**: `~/.asum/asum.json` in your home directory.

Upgrading from an older TOML config? See [Migrating from TOML to JSON](./docs/migrating-from-toml.md).
For a full template with all providers, see [asum.json.example](./asum.json.example).

### Minimal `asum.json`

```json
{
  "default_model": "openai/gpt-5.4",
  "providers": [
    {
      "slug": "openai",
      "type": "openai",
      "api_key": "YOUR_OPENAI_API_KEY"
    }
  ]
}
```

### Configuration Reference

Because JSON does not allow comments, here is the full schema reference. Unknown keys are rejected by `asum`.

| Key                                                                  | Required    | Description                                                                                                                                                                                                                  |
| :------------------------------------------------------------------- | :---------- | :--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `default_model`                                                      | Yes         | Primary model in `"slug/model"` format. Splits at the first `/` so model IDs containing `/` (for example, `groq/openai/gpt-oss-120b`) work.                                                                                  |
| `fallback_models`                                                    | No          | Ordered list of `"slug/model"` strings tried sequentially when the primary model fails.                                                                                                                                      |
| `defaults`                                                           | No          | Default generation parameters inherited by all providers: `max_output_tokens`, `reasoning`, `temperature`, `top_p`.                                                                                                          |
| `providers`                                                          | Yes         | Array of provider definitions.                                                                                                                                                                                               |
| `providers[].slug`                                                   | Yes         | Unique non-empty identifier without `/`, referenced by `default_model` and `fallback_models`.                                                                                                                                |
| `providers[].type`                                                   | Yes         | API wire protocol: `"openai"`, `"gemini"`, or `"claude"`.                                                                                                                                                                    |
| `providers[].url`                                                    | No          | Base URL override. Defaults to `https://api.openai.com/v1`, `https://generativelanguage.googleapis.com/v1beta`, or `https://api.anthropic.com/v1`.                                                                           |
| `providers[].api_key`                                                | Conditional | Required for referenced providers, except when `auth` is `"gcloud"` or `type` is `"openai"` with a custom `url` (such as Ollama).                                                                                            |
| `providers[].auth`                                                   | No          | Set to `"gcloud"` for Google Vertex AI (`type: "gemini"` with an explicit `https://` `url` on `googleapis.com`). Runs `gcloud auth print-access-token` lazily on request.                                                    |
| `providers[].headers`                                                | No          | Map of extra HTTP headers. Applied last so they can override default headers.                                                                                                                                                |
| `providers[].extra_body`                                             | No          | JSON object deeply merged last into the request body.                                                                                                                                                                        |
| `providers[].max_output_tokens`, `reasoning`, `temperature`, `top_p` | No          | Per-provider overrides. Omit to inherit from `defaults`; set to `null` to omit the parameter from requests (note: `max_output_tokens: null` is invalid for `claude`, which defaults to `8192`).                              |
| `diff`                                                               | No          | Diff settings: `max_length` (default `36000`), `extensions` (default common code/config globs), `tree_view` (default `true`), `reduction_mode` (`"file"` or `"hunk"`, default `"file"`), `max_hunks_per_file` (default `3`). |
| `prompts`                                                            | No          | Custom prompt templates: `system` and `user` (must contain `{{diff}}`).                                                                                                                                                      |

### Provider Fallback and `extra_body` Example

```json
{
  "default_model": "gemini/gemini-2.5-flash",
  "fallback_models": ["claude/claude-sonnet-4-6", "ollama/qwen2.5-coder:3b"],
  "defaults": {
    "max_output_tokens": 4096,
    "temperature": 0.1
  },
  "providers": [
    {
      "slug": "gemini",
      "type": "gemini",
      "api_key": "YOUR_GEMINI_API_KEY",
      "extra_body": {
        "generationConfig": {
          "thinkingConfig": {
            "thinkingBudget": 1024
          }
        }
      }
    },
    {
      "slug": "claude",
      "type": "claude",
      "api_key": "YOUR_ANTHROPIC_API_KEY",
      "reasoning": "low"
    },
    {
      "slug": "ollama",
      "type": "openai",
      "url": "http://localhost:11434/v1"
    }
  ]
}
```

### Config Verification

Validate your configuration before running `asum`:

```bash
asum verify
```

---

## Testing & Coverage

### Running Tests

```bash
make test
```

### Coverage Report

```bash
# Prerequisites
cargo install grcov
rustup component add llvm-tools-preview

# Run the coverage generator
make coverage
```

The HTML report is generated at `./coverage/index.html`.

---

## CI/CD and Automation

For details on how pre-compiled binaries are built and released via GitHub Actions, see [Automation and Releases Documentation](./docs/automation-and-releases.md).
