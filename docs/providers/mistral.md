# Mistral AI Provider

Mistral AI provides open-weights and commercial models through an OpenAI-compatible endpoint (`type: "openai"`).

## Requirements

1. Obtain a Mistral API key from the [Mistral Console](https://console.mistral.ai/).
2. Choose a model such as `mistral-small-latest`.

## Configuration

Add a `mistral` provider to your `asum.json`:

```json
{
  "default_model": "mistral/mistral-small-latest",
  "providers": [
    {
      "slug": "mistral",
      "type": "openai",
      "url": "https://api.mistral.ai/v1",
      "api_key": "YOUR_MISTRAL_API_KEY",
      "reasoning": null
    }
  ]
}
```

Accepted `reasoning` values depend on the model. For example, Mistral Small 4 accepts only `"none"` and `"high"`, while Mistral Large 4 accepts `"low"`, `"medium"`, and `"high"`.

`asum` appends `/chat/completions` to `url` automatically.
