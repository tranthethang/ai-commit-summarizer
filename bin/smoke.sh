#!/bin/bash

# Navigate to the project root directory (parent of bin)
cd "$(dirname "$0")/.."

# Compile the smoke test binary first so build failures are not reported as provider failures
if ! cargo test --test smoke_real_api_test --no-run; then
    echo "FAIL  smoke test build failed"
    exit 1
fi

ran=0
passed=0
failed=0
skipped=0

run_provider() {
    local label="$1"
    local env_var="$2"
    local test_name="$3"

    if [ -z "${!env_var:-}" ]; then
        echo "SKIP  ${label} (set ${env_var})"
        skipped=$((skipped + 1))
        return
    fi

    ran=$((ran + 1))
    if cargo test --test smoke_real_api_test -- --ignored --exact "${test_name}"; then
        echo "PASS  ${label}"
        passed=$((passed + 1))
    else
        echo "FAIL  ${label}"
        failed=$((failed + 1))
    fi
}

run_provider "gemini" "GEMINI_API_KEY" "smoke_gemini"
run_provider "vertex" "ASUM_SMOKE_GCP_PROJECT" "smoke_vertex"
run_provider "openai" "OPENAI_API_KEY" "smoke_openai"
run_provider "claude" "ANTHROPIC_API_KEY" "smoke_claude"

echo "Summary: ${passed} passed, ${failed} failed, ${skipped} skipped"

if [ "${failed}" -ne 0 ] || [ "${ran}" -eq 0 ]; then
    exit 1
fi
