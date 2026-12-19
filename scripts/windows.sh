#!/usr/bin/env bash
set -euo pipefail

# POSIX cross-packaging wrapper for Windows targets (delegates to pwsh or cargo-xwin).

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

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[windows v$VERSION] Dry-run plan:"
  echo "  - If pwsh is installed: delegate to scripts/windows.ps1 -Arch all -OutDir $OUT_DIR -DryRun"
  echo "  - Otherwise cross-build with cargo-xwin for x86_64-pc-windows-msvc and aarch64-pc-windows-msvc"
  echo "  - Archive portable .zip packages inside $OUT_DIR"
  exit 0
fi

if command -v pwsh >/dev/null 2>&1; then
  exec pwsh "$SCRIPT_DIR/windows.ps1" -Arch all -OutDir "$OUT_DIR"
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

command -v cargo-xwin >/dev/null 2>&1 || { echo "ERROR: Neither pwsh nor cargo-xwin found." >&2; exit 1; }
command -v zip >/dev/null 2>&1 || { echo "ERROR: zip not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

for t in x86_64-pc-windows-msvc aarch64-pc-windows-msvc; do
  cargo xwin build --release --target "$t" -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui
  stage="$OUT_DIR/stage-win-$t"
  rm -rf "$stage"
  mkdir -p "$stage"
  for b in ade-ui.exe ade-daemon.exe ade-pty-shim.exe ade.exe ade-tui.exe; do
    cp "$REPO_ROOT/target/$t/release/$b" "$stage/"
  done
  cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
  (cd "$stage" && zip -r "$OUT_DIR/sharbh-v$VERSION-$t.zip" .)
  rm -rf "$stage"
done
