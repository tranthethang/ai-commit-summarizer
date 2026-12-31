# Google Gemini Provider

Google's Gemini API provides fast, high-quality models via the `generateContent` endpoint (`type: "gemini"`).

## Requirements

1. Obtain an API key from [Google AI Studio](https://aistudio.google.com/).
2. Choose a model such as `gemini-3.5-flash-lite`.

## Configuration

Add a `gemini` provider to your `asum.json`:

```json
{
  "default_model": "gemini/gemini-3.5-flash-lite",
  "providers": [
    {
      "slug": "gemini",
      "type": "gemini",
      "api_key": "YOUR_GEMINI_API_KEY",
      "reasoning": "low"
    }
  ]
}
```

## Reasoning and `extra_body`

- `reasoning` maps to `generationConfig.thinkingConfig.thinkingLevel` (used by Gemini 3 models).
- For Gemini 2.5 models that use `thinkingBudget`, set `"reasoning": null` and pass `extra_body`:

```json
{
  "slug": "gemini",
  "type": "gemini",
  "api_key": "YOUR_GEMINI_API_KEY",
  "reasoning": null,
  "extra_body": {
    "generationConfig": {
      "thinkingConfig": {
        "thinkingBudget": 1024
      }
    }
  }
}
```

## Custom URL

If you route requests through a proxy, include `/v1beta` in the base `url` (`asum` appends `/models/{model}:generateContent`):

```json
{
  "slug": "gemini",
  "type": "gemini",
  "api_key": "YOUR_GEMINI_API_KEY",
  "url": "https://your-custom-proxy.example.com/v1beta"
}
```
