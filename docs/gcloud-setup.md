# Google Cloud CLI (gcloud) Setup Guide

This guide explains how to install and authenticate the Google Cloud CLI (`gcloud`) on your system to use Google Vertex AI (`type: "gemini"`, `auth: "gcloud"`) with `asum`.

## Installation

You can install the Google Cloud CLI using Homebrew (recommended for macOS) or the official interactive installer.

### Method 1: Using Homebrew (macOS)

1. Update Homebrew and install the `gcloud-cli` cask:
   ```bash
   brew update && brew install --cask gcloud-cli
   ```

2. Add the `gcloud` binaries to your shell's search path. Open your shell profile file (e.g., `~/.zshrc` or `~/.bash_profile`) and add:
   ```bash
   export PATH="$(brew --prefix)/share/google-cloud-sdk/bin:$PATH"
   ```

3. Reload your shell configuration:
   ```bash
   source ~/.zshrc
   ```

### Method 2: Official Interactive Installer

If you are not using Homebrew or are on another operating system:

1. Determine your processor architecture.
2. Download the archive from the official [Google Cloud SDK Install Page](https://cloud.google.com/sdk/docs/install).
3. Extract the archive to a directory of your choice.
4. Run the installation script:
   ```bash
   ./google-cloud-sdk/install.sh
   ```
5. Follow the prompts to configure your path and restart your terminal.

---

## Verification

Verify that `gcloud` is installed:

```bash
gcloud --version
```

---

## Authentication for Vertex AI

### 1. Log In

```bash
gcloud auth login
```

### 2. Configure Your Default Project

```bash
gcloud config set project YOUR_GCP_PROJECT_ID
```

### 3. Authenticate Application Default Credentials (ADC)

```bash
gcloud auth application-default login
```

Verify that token generation succeeds:

```bash
gcloud auth print-access-token
```

When a provider in `asum.json` sets `"auth": "gcloud"`, `asum` runs `gcloud auth print-access-token` lazily when making a request to Vertex AI. See the [Vertex AI Setup Guide](./providers/vertexai.md) for the `asum.json` configuration.
