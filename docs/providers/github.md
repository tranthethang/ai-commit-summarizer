# GitHub Models Provider

GitHub Models exposes an OpenAI-compatible inference endpoint (`type: "openai"`) authenticated with a GitHub Personal Access Token (PAT).

## Requirements

1. Create a GitHub PAT with `models:read` permission in [GitHub Developer Settings](https://github.com/settings/tokens).
2. Choose a model such as `openai/gpt-4o-mini`.

## Configuration

Add a `github` provider to your `asum.json`. Note that `asum` splits `default_model` at the first `/`, so `github/openai/gpt-4o-mini` resolves to slug `github` and model `openai/gpt-4o-mini`.

```json
{
  "default_model": "github/openai/gpt-4o-mini",
  "providers": [
    {
      "slug": "github",
      "type": "openai",
      "url": "https://models.github.ai/inference",
      "api_key": "YOUR_GITHUB_PAT",
      "headers": {
        "Accept": "application/vnd.github+json",
        "X-GitHub-Api-Version": "2022-11-28"
      },
      "reasoning": null
    }
  ]
}
```

`asum` appends `/chat/completions` to `url` automatically.
