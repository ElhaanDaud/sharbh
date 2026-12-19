#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh Tablet apps (iPadOS and Android Tablet >= 768 px split-pane + stylus).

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
  echo "[tablet v$VERSION] Dry-run plan:"
  echo "  - iPadOS: cargo build --release --target aarch64-apple-ios -p srx-mobile -p srx-editor -> sharbh-ipados-v$VERSION.ipa"
  echo "  - Android Tablet: cargo ndk (-t arm64-v8a -t x86_64) build --release -p srx-mobile -p srx-editor"
  echo "  - Package large-screen bundle -> sharbh-android-tablet-v$VERSION.aab and .apk"
  exit 0
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"

if [ "$(uname -s)" = "Darwin" ] && command -v xcodebuild >/dev/null 2>&1; then
  cargo build --release --target aarch64-apple-ios -p srx-mobile -p srx-editor
  xcodebuild -create-xcframework \
    -library "$REPO_ROOT/target/aarch64-apple-ios/release/libsrx_mobile.a" \
    -output "$OUT_DIR/SrxTablet.xcframework"
fi

if command -v cargo-ndk >/dev/null 2>&1; then
  cargo ndk -t arm64-v8a -t x86_64 -o "$OUT_DIR/android-tablet-jniLibs" build --release -p srx-mobile -p srx-editor
fi
