#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh v0.1.0 CLI and TUI runtime set (9 binaries across 3 isolated Cargo passes)
# for macOS, Linux, and Windows.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION="$(tr -d ' \t\r\n' < "$REPO_ROOT/VERSION")"
OUT_DIR="$REPO_ROOT/dist/v$VERSION"
DRY_RUN=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out) OUT_DIR="${2:-}"; shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "ERROR: Unknown argument: $1" >&2; exit 1 ;;
  esac
done

TRIPLES="aarch64-apple-darwin x86_64-apple-darwin x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu x86_64-pc-windows-msvc aarch64-pc-windows-msvc"
V01_BINS="srxd srx-proxy srx-jail srx-pty srx-llm srx-agent srx-lint srx srx-tui"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[cli v$VERSION] Dry-run plan (9 binaries across 3 isolated Cargo passes):"
  for t in $TRIPLES; do
    echo "  - Target $t:"
    echo "      Pass 1: cargo build --release --target $t -p srxd --no-default-features"
    echo "      Pass 2: cargo build --release --target $t -p srx-sandbox --bins --features proxy,jail"
    echo "      Pass 3: cargo build --release --target $t -p srx-pty -p srx-llm -p srx-agent -p srx-lint -p srx -p srx-tui"
    case "$t" in
      *windows*) echo "      Archive ($V01_BINS) -> $OUT_DIR/sharbh-cli-v$VERSION-$t.zip" ;;
      *) echo "      Archive ($V01_BINS) -> $OUT_DIR/sharbh-cli-v$VERSION-$t.tar.gz" ;;
    esac
  done
  echo "  - Emit Homebrew formula template (9 binaries) -> $OUT_DIR/sharbh.rb"
  echo "  - Emit Scoop manifest template (9 binaries) -> $OUT_DIR/sharbh.json"
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srxd" ]; then
  echo "ERROR: Runtime crate crates/srxd not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

for t in $TRIPLES; do
  # Pass 1: immutable daemon without sandbox proxy/kdf feature unification.
  cargo build --release --target "$t" -p srxd --no-default-features
  # Pass 2: isolated proxy and Argon2id KDF helper binaries.
  cargo build --release --target "$t" -p srx-sandbox --bins --features proxy,jail
  # Pass 3: remaining v0.1.0 CLI, TUI, PTY, LLM, agent, and lint binaries.
  cargo build --release --target "$t" -p srx-pty -p srx-llm -p srx-agent -p srx-lint -p srx -p srx-tui

  stage="$OUT_DIR/stage-cli-$t"
  rm -rf "$stage"
  mkdir -p "$stage"
  cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
  case "$t" in
    *windows*)
      for b in $V01_BINS; do
        cp "$REPO_ROOT/target/$t/release/$b.exe" "$stage/"
      done
      (cd "$stage" && zip -r "$OUT_DIR/sharbh-cli-v$VERSION-$t.zip" .)
      ;;
    *)
      for b in $V01_BINS; do
        cp "$REPO_ROOT/target/$t/release/$b" "$stage/"
      done
      tar -czf "$OUT_DIR/sharbh-cli-v$VERSION-$t.tar.gz" -C "$stage" .
      ;;
  esac
  rm -rf "$stage"
done

cat > "$OUT_DIR/sharbh.rb" <<EOF
class Sharbh < Formula
  desc "Modular pure-Rust Agentic Development Environment (CLI and TUI)"
  homepage "https://github.com/sarvex/sharbh"
  version "$VERSION"
  license "MIT"
  url "https://github.com/sarvex/sharbh/releases/download/v$VERSION/sharbh-cli-v$VERSION-aarch64-apple-darwin.tar.gz"
  def install
    bin.install "srxd", "srx-proxy", "srx-jail", "srx-pty", "srx-llm", "srx-agent", "srx-lint", "srx", "srx-tui"
  end
end
EOF

cat > "$OUT_DIR/sharbh.json" <<EOF
{
  "version": "$VERSION",
  "description": "Modular pure-Rust Agentic Development Environment (CLI and TUI)",
  "homepage": "https://github.com/sarvex/sharbh",
  "license": "MIT",
  "architecture": {
    "64bit": {
      "url": "https://github.com/sarvex/sharbh/releases/download/v$VERSION/sharbh-cli-v$VERSION-x86_64-pc-windows-msvc.zip",
      "bin": ["srxd.exe", "srx-proxy.exe", "srx-jail.exe", "srx-pty.exe", "srx-llm.exe", "srx-agent.exe", "srx-lint.exe", "srx.exe", "srx-tui.exe"]
    }
  }
}
EOF
