# Releasing

The release pipeline is fully automated once the repo + secrets are in place.
This document records the **one-time setup** plus the **per-release** steps.

## One-time setup

### 1. Create the GitHub repository

```bash
# After `gh auth login`:
gh repo create nlimpid/weread \
  --public \
  --description "LLM-friendly CLI for WeRead (微信读书) Agent Gateway" \
  --homepage "https://github.com/nlimpid/weread" \
  --source=. \
  --remote=origin \
  --push
```

Or via the web UI at <https://github.com/new>: name `weread`, public, **do not**
initialise with README/.gitignore/license (we already have them).

### 2. Add the crates.io publish token

1. Visit <https://crates.io/settings/tokens> and create a token named
   `weread-publish-ci` with scopes `publish-new` and `publish-update`.
2. In GitHub: <https://github.com/nlimpid/weread/settings/secrets/actions> →
   **New repository secret** named `CARGO_REGISTRY_TOKEN`, paste the token.

### 3. Initial push

```bash
git push -u origin main
```

CI (`.github/workflows/ci.yml`) will run fmt + clippy + unit tests on every
push/PR. Integration tests require `WEREAD_APIKEY`, so they are NOT exercised
in CI; the gating in `tests/integration_api.rs` makes them SKIP cleanly when
the env var is absent.

## Per-release

```bash
# Bump version in workspace Cargo.toml. Single source of truth.
$EDITOR Cargo.toml

# Verify everything still compiles and unit tests pass.
cargo test --lib --all

# (Optional) Verify what crates.io will receive.
cargo publish -p weread --dry-run --registry crates-io

# Commit + tag + push.
git commit -am "release: v0.1.1"
git tag v0.1.1
git push origin main --tags
```

Pushing the `v*` tag triggers two parallel workflows:

- `release.yml` — cross-builds for 6 targets and attaches the archives plus
  `checksums.txt` to a new GitHub Release. Targets:
  - `x86_64-unknown-linux-gnu`
  - `x86_64-unknown-linux-musl`
  - `aarch64-unknown-linux-gnu`
  - `x86_64-apple-darwin`
  - `aarch64-apple-darwin`
  - `x86_64-pc-windows-msvc`
- `publish.yml` — verifies `Cargo.toml` version matches the tag, then runs
  `cargo publish -p weread`. Requires the `CARGO_REGISTRY_TOKEN` secret.

If a workflow fails, fix forward in a new commit + new tag (e.g. `v0.1.2`).
Don't rewrite tags — crates.io versions are immutable.

## Manual re-run

Both workflows have `workflow_dispatch` triggers:

- `gh workflow run release.yml -f tag=v0.1.0`
- `gh workflow run publish.yml -f tag=v0.1.0 -f dry_run=true`

## Verifying a release

```bash
# crates.io: should appear within a few minutes after publish.yml succeeds.
curl -sS https://crates.io/api/v1/crates/weread | jq '.crate.max_version'

# GitHub Release: should list 6 archives + checksums.txt.
gh release view v0.1.0 --repo nlimpid/weread

# End-user install path.
cargo install weread
weread --version
```
