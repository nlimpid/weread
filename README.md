# weread

[![CI](https://github.com/nlimpid/weread/actions/workflows/ci.yml/badge.svg)](https://github.com/nlimpid/weread/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/weread.svg)](https://crates.io/crates/weread)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

LLM-friendly Rust CLI for the WeRead (微信读书) Agent Gateway.

This crate replaces a 9-file `weread-skills` bundle (~1000+ lines of
`⚠️ MUST`/`❌ 禁止` rules) with one typed binary, surfacing the same
capabilities to LLM agents through `--help` and structured JSON output.
The trap fields that the original SKILL.md tried to defuse with prose
("`progress: 1` means 1% not 100%", "shelf total = `books + albums + mp`",
"`totalReadTime` is seconds") are baked into the model types and the
default output, so the LLM cannot accidentally misread them.

## Install

### From crates.io (recommended)

```bash
cargo install weread
```

### Prebuilt binaries

Grab the archive for your platform from
[the latest GitHub Release](https://github.com/nlimpid/weread/releases/latest),
extract it, and put `weread` (or `weread.exe`) on your `PATH`.

Available targets:

| OS | Architecture | Asset |
|---|---|---|
| Linux  | x86_64  (glibc) | `weread-<ver>-x86_64-unknown-linux-gnu.tar.gz`  |
| Linux  | x86_64  (musl)  | `weread-<ver>-x86_64-unknown-linux-musl.tar.gz` |
| Linux  | aarch64         | `weread-<ver>-aarch64-unknown-linux-gnu.tar.gz` |
| macOS  | x86_64 (Intel)  | `weread-<ver>-x86_64-apple-darwin.tar.gz`       |
| macOS  | aarch64 (M1+)   | `weread-<ver>-aarch64-apple-darwin.tar.gz`      |
| Windows| x86_64          | `weread-<ver>-x86_64-pc-windows-msvc.zip`       |

Each release includes a `checksums.txt` with sha256 hashes.

Quick install on Linux/macOS:

```bash
VERSION=$(curl -sSL "https://api.github.com/repos/nlimpid/weread/releases/latest" \
  | grep -m1 '"tag_name"' | sed -E 's/.*"v?([^"]+)".*/\1/')
TARGET="$(uname -m)-$(uname -s | tr A-Z a-z)"
case "$TARGET" in
  x86_64-darwin)  TARGET=x86_64-apple-darwin ;;
  arm64-darwin)   TARGET=aarch64-apple-darwin ;;
  x86_64-linux)   TARGET=x86_64-unknown-linux-gnu ;;
  aarch64-linux)  TARGET=aarch64-unknown-linux-gnu ;;
esac
curl -sSL "https://github.com/nlimpid/weread/releases/download/v${VERSION}/weread-${VERSION}-${TARGET}.tar.gz" | tar xz
sudo mv "weread-${VERSION}-${TARGET}/weread" /usr/local/bin/
```

### From source

```bash
git clone https://github.com/nlimpid/weread.git
cd weread
cargo install --path weread
```

After installing, run `weread --help` to see all subcommands.

## Authentication

```bash
export WEREAD_APIKEY=wrk-xxxxxxxxxxxxxxxx
```

The CLI also accepts `WEREAD_API_KEY` (the form used in the original SKILL.md).

## Layout

```
.
├── Cargo.toml           # workspace
├── SKILL.md             # ~50-line skill manifest (replaces 9 files)
├── weread/              # the CLI + library
│   ├── src/
│   │   ├── cli.rs       # clap-derived subcommands
│   │   ├── client.rs    # gateway HTTP client + JSON normalization
│   │   ├── error.rs
│   │   ├── models/      # typed request/response for all 16 APIs
│   │   ├── output.rs
│   │   └── telemetry.rs # logforth + fastrace
│   └── tests/
│       └── integration_api.rs  # 17 tests covering every API
└── xtask/               # `cargo xtask ci` runs fmt + clippy + test
```

## Running tests

```bash
# Unit tests don't need credentials.
cargo test -p weread --lib

# Integration tests hit the real gateway; need WEREAD_APIKEY in env.
source ~/.zshrc           # if your key lives in zshrc
cargo test -p weread --test integration_api
```

Tests gate on the env var: when `WEREAD_APIKEY` is unset they print `SKIP`
and pass, so a fresh checkout doesn't fail CI before keys are configured.

## What's covered

| # | API | CLI command |
|---|-----|-------------|
| 1 | `/_list` | `weread list-apis` |
| 2 | `/store/search` | `weread search <keyword>` |
| 3 | `/shelf/sync` | `weread shelf sync` / `weread shelf count` |
| 4 | `/book/info` | `weread book info <bookId>` |
| 5 | `/book/chapterinfo` | `weread book chapters <bookId>` |
| 6 | `/book/getprogress` | `weread book progress <bookId>` |
| 7 | `/user/notebooks` | `weread notes notebooks` |
| 8 | `/book/bookmarklist` | `weread notes bookmarks <bookId>` |
| 9 | `/review/list/mine` | `weread notes mine <bookId>` |
| 10 | `/book/underlines` | `weread notes underlines <bookId> <chapterUid>` |
| 11 | `/book/bestbookmarks` | `weread notes best-bookmarks <bookId>` |
| 12 | `/book/readreviews` | `weread notes read-reviews <bookId> <chapterUid> <range>...` |
| 13 | `/review/single` | `weread notes single <reviewId>` |
| 14 | `/review/list` | `weread reviews <bookId>` |
| 15 | `/book/recommend` | `weread recommend` |
| 16 | `/book/similar` | `weread similar <bookId>` (gateway currently returns -2003) |
| 17 | `/readdata/detail` | `weread read-stats --mode <weekly\|monthly\|annually\|overall>` |

## Design notes

- **JSON-first output**: `--format json` (default) emits compact one-line JSON,
  easy for an LLM to parse. `--format pretty` for humans.
- **Typed models**: every endpoint has a `serde`-derived response type.
  Fields keep server names (`bookId`, `chapterUid`) via `#[serde(rename)]`
  so the JSON output is a stable contract.
- **Integer-as-float coercion**: the gateway occasionally sends ints as
  `userVid: 66477760.0`. `client.rs` walks the response tree and rewrites
  every `f64` with `fract() == 0.0` back to `i64` before model decode.
- **No `params:` nesting**: SKILL.md called this out as a footgun. The
  client flattens all caller fields at the top level next to `api_name`
  and `skill_version`, matching `/_list`'s declared contract.
- **Shelf totals**: `weread shelf count` returns `visible = books + albums
  + (mp ? 1 : 0)` directly, so callers don't have to remember the
  formula that SKILL.md spent ~50 lines repeating.

## Tracing

`weread --verbose` enables debug logs and emits fastrace spans for each
gateway call. Logs go to stderr; data goes to stdout.

## Releasing

Maintainer workflow:

```bash
# 1. bump version in Cargo.toml workspace block
# 2. commit + tag
git commit -am "release: v0.1.1"
git tag v0.1.1
git push origin main --tags
```

Pushing the tag triggers:

- `release.yml`: cross-builds six target archives and attaches them (plus
  `checksums.txt`) to a GitHub Release named after the tag.
- `publish.yml`: publishes the crate to crates.io (requires
  `CARGO_REGISTRY_TOKEN` repository secret).

## License

Apache-2.0.
