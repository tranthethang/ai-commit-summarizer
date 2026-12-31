#!/bin/bash

# Set the package version in Cargo.toml and Cargo.lock for a release build.
# The change is not meant to be committed: git keeps 0.0.0.
# Usage: bin/set-version.sh <X.M.Z>

set -euo pipefail

VERSION="${1:-}"
if ! [[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then
    echo "Usage: bin/set-version.sh <X.M.Z>" >&2
    exit 1
fi

cd "$(dirname "$0")/.."

# Only the [package] version starts a line with `version = `.
sed -i.bak "s/^version = \".*\"$/version = \"$VERSION\"/" Cargo.toml
rm -f Cargo.toml.bak
cargo update --workspace --quiet

ACTUAL=$(cargo pkgid --locked | sed 's/.*[@#]//')
if [ "$ACTUAL" != "$VERSION" ]; then
    echo "Error: package version is $ACTUAL, expected $VERSION" >&2
    exit 1
fi
