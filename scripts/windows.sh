#!/usr/bin/env bash
set -euo pipefail

# POSIX cross-packaging wrapper for Windows targets (delegates to pwsh or cargo-xwin).
# Bundles all 14 v0.1.0 desktop binaries across 3 isolated Cargo passes (excludes srx-drive; v0.2.0 expands to 16).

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

DESKTOP_BINS="srxd srx-proxy srx-jail srx-ui srx-pty srx srx-tui srx-agent srx-llm srx-index srx-verify srx-oracle srx-lint srx-relay"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[windows v$VERSION] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
  echo "  - If pwsh is installed: delegate to scripts/windows.ps1 -Arch all -OutDir $OUT_DIR -DryRun"
  echo "  - Otherwise cross-build with cargo-xwin for x86_64-pc-windows-msvc and aarch64-pc-windows-msvc:"
  echo "      Pass 1: cargo xwin build --release -p srxd --no-default-features"
  echo "      Pass 2: cargo xwin build --release -p srx-sandbox --bins --features proxy,jail"
  echo "      Pass 3: cargo xwin build --release -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
  echo "  - Archive portable .zip packages ($DESKTOP_BINS) inside $OUT_DIR"
  echo "  - Native pwsh path also emits WiX v4 .msi, .msix, and winget v1.6 manifest"
  exit 0
fi

if command -v pwsh >/dev/null 2>&1; then
  exec pwsh "$SCRIPT_DIR/windows.ps1" -Arch all -OutDir "$OUT_DIR"
fi

if [ ! -d "$REPO_ROOT/crates/srxd" ]; then
  echo "ERROR: Runtime crate crates/srxd not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo-xwin >/dev/null 2>&1 || { echo "ERROR: Neither pwsh nor cargo-xwin found." >&2; exit 1; }
command -v zip >/dev/null 2>&1 || { echo "ERROR: zip not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

for t in x86_64-pc-windows-msvc aarch64-pc-windows-msvc; do
  # Pass 1: immutable daemon without sandbox proxy/kdf feature unification.
  cargo xwin build --release --target "$t" -p srxd --no-default-features
  # Pass 2: isolated proxy and single-threaded jail trampoline binaries.
  cargo xwin build --release --target "$t" -p srx-sandbox --bins --features proxy,jail
  # Pass 3: GUI desktop, relay, verify, index, oracle, and v0.1.0 runtime binaries (excludes dev/CI srx-drive; v0.2.0 expands to 16).
  cargo xwin build --release --target "$t" -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay

  stage="$OUT_DIR/stage-win-$t"
  rm -rf "$stage"
  mkdir -p "$stage"
  for b in $DESKTOP_BINS; do
    cp "$REPO_ROOT/target/$t/release/$b.exe" "$stage/"
  done
  cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
  (cd "$stage" && zip -r "$OUT_DIR/sharbh-v$VERSION-$t.zip" .)
  rm -rf "$stage"
done
