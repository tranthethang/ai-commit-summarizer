# Google Vertex AI Provider

Google Cloud Vertex AI runs Gemini models inside your GCP project using `type: "gemini"` and `auth: "gcloud"`.

## Requirements

1. A Google Cloud Platform (GCP) project with the **Vertex AI API** enabled.
2. The `gcloud` CLI installed and authenticated (see the [gcloud Setup Guide](../gcloud-setup.md)).

## Configuration

Put your GCP project ID and location directly in the base `url`. `asum` appends `/models/{model}:generateContent` and runs `gcloud auth print-access-token` lazily when making a request.

### Regional Endpoint

```json
{
  "default_model": "vertex/gemini-2.5-flash",
  "providers": [
    {
      "slug": "vertex",
      "type": "gemini",
      "auth": "gcloud",
      "url": "https://us-central1-aiplatform.googleapis.com/v1/projects/YOUR_GCP_PROJECT_ID/locations/us-central1/publishers/google",
      "reasoning": null
    }
  ]
}
```

### Global Endpoint

```json
{
  "slug": "vertex",
  "type": "gemini",
  "auth": "gcloud",
  "url": "https://aiplatform.googleapis.com/v1/projects/YOUR_GCP_PROJECT_ID/locations/global/publishers/google",
  "reasoning": null
}
```

## Notes

- `auth: "gcloud"` requires `type: "gemini"` and an explicit `https://` `url` on `googleapis.com`. Other hosts are rejected, so that a config file cannot send your Google Cloud token elsewhere.
- Static `access_token` values are not supported; authenticate via `gcloud`.
