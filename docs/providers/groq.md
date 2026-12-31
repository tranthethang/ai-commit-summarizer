# Groq Provider

Groq provides fast LPU inference through an OpenAI-compatible endpoint (`type: "openai"`).

## Requirements

1. Obtain a Groq API key from the [Groq Console](https://console.groq.com/keys).
2. Choose a model such as `openai/gpt-oss-120b`.

## Configuration

Add a `groq` provider to your `asum.json`:

```json
{
  "default_model": "groq/openai/gpt-oss-120b",
  "providers": [
    {
      "slug": "groq",
      "type": "openai",
      "url": "https://api.groq.com/openai/v1",
      "api_key": "YOUR_GROQ_API_KEY",
      "reasoning": "low"
    }
  ]
}
```

Notes:
- `url` is the base URL (`https://api.groq.com/openai/v1`); `asum` appends `/chat/completions`.
- `asum` splits `default_model` at the first `/`, so the example resolves to slug `groq` and model `openai/gpt-oss-120b`.
- `openai/gpt-oss-120b` accepts `"low"`, `"medium"`, and `"high"` for `reasoning`. Use `null` for models that do not support it.
