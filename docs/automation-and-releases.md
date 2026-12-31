# CI/CD Automation and Releases

This document describes the automated build and release pipeline for `asum`. The automation is built using **GitHub Actions**.

## Overview

A maintainer starts each release by hand from the Actions tab. The workflow computes the version, builds binaries for each platform, publishes the crate to crates.io, and creates a GitHub Release. Merging into `main` does not release anything.

## Versioning

The version is `X.M.Z`. The git tag is `vX.M.Z`.

- `X` starts at `0`. It rises only when the workflow input `major` is true.
- `M` is the month of the release in `Asia/Ho_Chi_Minh`. It is `1` to `12`, with no zero padding.
- `Z` is the release count in that month. It is `0` to `99`.

`bin/next-version.sh` computes the next version from the highest `v*` tag:

| Case | Next version |
| :--- | :--- |
| No `v*` tag yet | `0.M.0` |
| `major` is true | `X+1.M.0` |
| Same month as the highest tag | `X.M.Z+1` |
| Later month | `X.M.0` |

The script refuses when `Z` would pass `99`, when a `v*` tag does not match `vX.M.Z`, or when the new version is not higher than the highest tag. January after December is the usual case for the last one: set `major` to true.

`Cargo.toml` in git stays at `0.0.0`, so a local build reports `asum 0.0.0`. Tags are the only source of the version. `bin/set-version.sh` sets it during the release, and that change is not committed.

## Supported Platforms

Currently, the pipeline compiles binaries for:
- `x86_64-unknown-linux-musl` (Linux x86_64, statically linked for broad distro compatibility)
- `x86_64-apple-darwin` (macOS Intel)
- `aarch64-apple-darwin` (macOS Apple Silicon)

## Workflow Details (`release.yml`)

1. **Trigger:** Run the workflow manually on `main`. It refuses any other branch.
2. **Version:** `bin/next-version.sh` computes the version from the tags.
3. **CI:** The lint and test jobs in `ci.yml` must pass.
4. **Build:** Each target is built with the release version and packed as `asum-<target>.tar.gz`. Linux uses the `musl` target and `rustls-tls`, so the binary does not depend on GLIBC or OpenSSL.
5. **Publish:** The job checks the Linux binary, runs `cargo publish --dry-run`, pushes the tag, and publishes the crate.
6. **Release:** The job installs the published crate, checks `asum --version`, and creates the GitHub Release with the binaries.

The release is complete only after the last job passes. If publishing fails after the tag is pushed, run the workflow again. It takes the next number.

## First Publish and Trusted Publishing

The workflow uses crates.io trusted publishing, so the repository stores no token. A trusted publisher can be added only after the crate exists, so publish the first version by hand from an up-to-date `main`:

```bash
version=$(./bin/next-version.sh)
./bin/set-version.sh "$version"
cargo login
cargo publish --locked --allow-dirty
git tag "v$version"
git push origin "v$version"
git restore Cargo.toml Cargo.lock
```

Then open the crate settings on crates.io and add a GitHub trusted publisher with owner `tranthethang`, repository `ai-commit-summarizer`, and workflow `release.yml`.

The manual publish creates no GitHub Release. Run the workflow once afterwards so that `bin/install.sh` has binaries to download.

## Installation Scripts

The `bin/install.sh` script provides a user-friendly mechanism for downloading and installing the pre-compiled binary.
- It detects the user's OS (`uname -s`) and architecture (`uname -m`).
- It constructs the URL to the corresponding asset in the newest GitHub Release.
- It uses `curl` to download and extract the tarball.
- Finally, it copies the binary to `/usr/local/bin` (using `sudo`).

The `bin/uninstall.sh` simply removes the binary from `/usr/local/bin`.

## Maintenance

If you need to support additional platforms (e.g., Windows), you can:
1. Update the `matrix` under `jobs.build.strategy` in `.github/workflows/release.yml` with the new OS runner and Rust target.
2. Ensure the packaging steps handle `.exe` files or different archive formats if required (e.g., `.zip` for Windows).
3. Update `bin/install.sh`'s OS detection logic if the new platform uses a bash-compatible shell. For Windows native, consider adding a `.ps1` installation script instead.
