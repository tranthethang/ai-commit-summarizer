# OpenAI Provider

OpenAI models use the Chat Completions protocol (`type: "openai"`).

## Requirements

1. Obtain an API key from the [OpenAI Developer Platform](https://platform.openai.com/api-keys).
2. Ensure your account has API billing enabled.

## Configuration

Add an `openai` provider to your `asum.json`:

```json
{
  "default_model": "openai/gpt-6-luna",
  "providers": [
    {
      "slug": "openai",
      "type": "openai",
      "api_key": "YOUR_OPENAI_API_KEY",
      "reasoning": "low"
    }
  ]
}
```

## Notes

- Leave out `temperature` and `top_p` when `reasoning` is enabled. Third-party sources report that `gpt-6-luna` accepts them only with reasoning off, and older reasoning models reject them always. If `defaults` sets them, add `"temperature": null` and `"top_p": null` to this provider.
- Default base URL: `https://api.openai.com/v1` (`asum` appends `/chat/completions`).
- When the URL host is `api.openai.com`, `max_output_tokens` is sent as `max_completion_tokens`. For all other hosts, it is sent as `max_tokens`.
- For local or third-party OpenAI-compatible servers (such as vLLM or LM Studio), set `url` to the server's `/v1` base URL. An `api_key` is optional when using a custom `url`.
