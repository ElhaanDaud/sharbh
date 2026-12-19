#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh TV 10-foot wallboard apps (Apple tvOS, Android TV / Google TV, and Linux/Web kiosk).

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
  echo "[tv v$VERSION] Dry-run plan:"
  echo "  - tvOS: cargo build --release --target aarch64-apple-tvos -p srx-mobile -p srx-tv -> SrxTv.xcframework -> sharbh-tvos-v$VERSION.ipa"
  echo "  - Android TV: cargo ndk (-t arm64-v8a -t armeabi-v7a -t x86_64) build --release -p srx-mobile -p srx-tv -> sharbh-android-tv-v$VERSION.aab and .apk"
  echo "  - Kiosk TV: bundle srx-ui --kiosk-tv and srx-web TV dashboard -> sharbh-tv-kiosk-v$VERSION.tar.gz"
  exit 0
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

mkdir -p "$OUT_DIR"

if [ "$(uname -s)" = "Darwin" ] && command -v xcodebuild >/dev/null 2>&1; then
  cargo build --release --target aarch64-apple-tvos -p srx-mobile -p srx-tv
  xcodebuild -create-xcframework \
    -library "$REPO_ROOT/target/aarch64-apple-tvos/release/libsrx_mobile.a" \
    -output "$OUT_DIR/SrxTv.xcframework"
fi

if command -v cargo-ndk >/dev/null 2>&1; then
  cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 -o "$OUT_DIR/android-tv-jniLibs" build --release -p srx-mobile -p srx-tv
fi

if command -v cargo >/dev/null 2>&1; then
  cargo build --release -p srx-ui -p srx-web
  stage="$OUT_DIR/stage-tv-kiosk"
  rm -rf "$stage"
  mkdir -p "$stage"
  cp "$REPO_ROOT/target/release/srx-ui" "$stage/"
  cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
  tar -czf "$OUT_DIR/sharbh-tv-kiosk-v$VERSION.tar.gz" -C "$stage" .
  rm -rf "$stage"
fi
