# Google Vertex AI Provider

Google Cloud Vertex AI runs Gemini models inside your GCP project using `type: "gemini"` and `auth: "gcloud"`.

## Requirements

1. A Google Cloud Platform (GCP) project with the **Vertex AI API** enabled.
2. The `gcloud` CLI installed and authenticated (see the [gcloud Setup Guide](../gcloud-setup.md)).

## Configuration

Put your GCP project ID and location directly in the base `url`. `asum` appends `/models/{model}:generateContent` and runs `gcloud auth print-access-token` lazily when making a request.

### Global Endpoint

```json
{
  "default_model": "vertex/gemini-3.5-flash-lite",
  "providers": [
    {
      "slug": "vertex",
      "type": "gemini",
      "auth": "gcloud",
      "url": "https://aiplatform.googleapis.com/v1/projects/YOUR_GCP_PROJECT_ID/locations/global/publishers/google",
      "reasoning": "low"
    }
  ]
}
```

### Multi-Region Endpoint

The `us` and `eu` locations use a `.rep.googleapis.com` hostname. For `eu`, replace `us` with `eu` in both places.

```json
{
  "default_model": "vertex/gemini-3.5-flash-lite",
  "providers": [
    {
      "slug": "vertex",
      "type": "gemini",
      "auth": "gcloud",
      "url": "https://aiplatform.us.rep.googleapis.com/v1/projects/YOUR_GCP_PROJECT_ID/locations/us/publishers/google",
      "reasoning": "low"
    }
  ]
}
```

## Notes

- Model availability depends on the Vertex AI location. For `gemini-3.5-flash-lite`, Google lists `global`, `us`, `eu`, and `asia-south1`, and does not list `us-central1`.
- A single region such as `asia-south1` uses the `https://asia-south1-aiplatform.googleapis.com` hostname with `locations/asia-south1`.
- `auth: "gcloud"` requires `type: "gemini"` and an explicit `https://` `url` on `googleapis.com`. Other hosts are rejected, so that a config file cannot send your Google Cloud token elsewhere.
- Static `access_token` values are not supported; authenticate via `gcloud`.
