# Ollama Provider

Ollama runs large language models locally and exposes an OpenAI-compatible API at `http://localhost:11434/v1` (`type: "openai"`).

## Requirements

1. Install [Ollama](https://ollama.com/).
2. Pull a model such as `qwen2.5-coder:3b`:
   ```bash
   ollama pull qwen2.5-coder:3b
   ```
3. Ensure the Ollama server is running.

## Configuration

Add an `ollama` provider to your `asum.json`. Because `type` is `"openai"` with a custom `url`, no `api_key` is required:

```json
{
  "default_model": "ollama/qwen2.5-coder:3b",
  "providers": [
    {
      "slug": "ollama",
      "type": "openai",
      "url": "http://localhost:11434/v1",
      "reasoning": null
    }
  ]
}
```

`asum` appends `/chat/completions` to `url` automatically.
