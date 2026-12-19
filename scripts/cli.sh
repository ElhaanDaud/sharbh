#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh CLI (ade) and Ratatui TUI (ade-tui) for macOS, Linux, and Windows.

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

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[cli v$VERSION] Dry-run plan:"
  for t in $TRIPLES; do
    case "$t" in
      *windows*) echo "  - cargo build --release --target $t -p ade -p ade-tui -> $OUT_DIR/sharbh-cli-v$VERSION-$t.zip" ;;
      *) echo "  - cargo build --release --target $t -p ade -p ade-tui -> $OUT_DIR/sharbh-cli-v$VERSION-$t.tar.gz" ;;
    esac
  done
  echo "  - Emit Homebrew formula template -> $OUT_DIR/sharbh.rb"
  echo "  - Emit Scoop manifest template -> $OUT_DIR/sharbh.json"
  exit 0
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

for t in $TRIPLES; do
  cargo build --release --target "$t" -p ade -p ade-tui
  stage="$OUT_DIR/stage-cli-$t"
  rm -rf "$stage"
  mkdir -p "$stage"
  cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
  case "$t" in
    *windows*)
      cp "$REPO_ROOT/target/$t/release/ade.exe" "$REPO_ROOT/target/$t/release/ade-tui.exe" "$stage/"
      (cd "$stage" && zip -r "$OUT_DIR/sharbh-cli-v$VERSION-$t.zip" .)
      ;;
    *)
      cp "$REPO_ROOT/target/$t/release/ade" "$REPO_ROOT/target/$t/release/ade-tui" "$stage/"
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
    bin.install "ade", "ade-tui"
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
      "bin": ["ade.exe", "ade-tui.exe"]
    }
  }
}
EOF
