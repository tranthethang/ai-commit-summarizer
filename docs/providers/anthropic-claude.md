# Anthropic Claude Provider

Anthropic Claude models use the native Claude Messages API (`type: "claude"`).

## Requirements

1. Obtain an API key from the [Anthropic Console](https://console.anthropic.com/).
2. Choose a model such as `claude-sonnet-4-6`.

## Configuration

Add a `claude` provider to your `asum.json`:

```json
{
  "default_model": "claude/claude-sonnet-4-6",
  "providers": [
    {
      "slug": "claude",
      "type": "claude",
      "api_key": "YOUR_ANTHROPIC_API_KEY",
      "max_output_tokens": 8192,
      "reasoning": "low"
    }
  ]
}
```

## Notes

- Claude 4 models reject a request that sets both `temperature` and `top_p`. Newer models reject custom values for either. If `defaults` sets them, add `"temperature": null` and `"top_p": null` to this provider.
- Default base URL: `https://api.anthropic.com/v1` (`asum` appends `/messages`).
- Headers sent automatically: `x-api-key` and `anthropic-version: 2023-06-01`.
- `max_output_tokens` defaults to `8192` when omitted; setting it to `null` is a validation error because the Messages API requires `max_tokens`.
- `reasoning` maps to `output_config.effort`. If you want to pass a custom `thinking` object, add it via `extra_body`.
