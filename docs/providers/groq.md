# Groq Provider

Groq provides fast LPU inference through an OpenAI-compatible endpoint (`type: "openai"`).

## Requirements

1. Obtain a Groq API key from the [Groq Console](https://console.groq.com/keys).
2. Choose a model such as `llama-3.3-70b-versatile` or `openai/gpt-oss-120b`.

## Configuration

Add a `groq` provider to your `asum.json`:

```json
{
  "default_model": "groq/llama-3.3-70b-versatile",
  "providers": [
    {
      "slug": "groq",
      "type": "openai",
      "url": "https://api.groq.com/openai/v1",
      "api_key": "YOUR_GROQ_API_KEY",
      "reasoning": null
    }
  ]
}
```

Notes:
- `url` is the base URL (`https://api.groq.com/openai/v1`); `asum` appends `/chat/completions`.
- For models with `/` in their ID (such as `openai/gpt-oss-120b`), set `"default_model": "groq/openai/gpt-oss-120b"` and optionally set `"reasoning": "low"` or `"medium"`.
