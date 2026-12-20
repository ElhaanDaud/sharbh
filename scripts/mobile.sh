#!/usr/bin/env bash
set -euo pipefail

# Package v0.1.0 (0E) Universal Sharbh Mobile and Tablet apps (iOS/iPadOS and Adaptive Android Phone/Tablet)
# sharing the single unified libsrx_mobile.{a,so} C-ABI (srx_mobile.h, 8 symbols).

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

HEADERS_DIR="$REPO_ROOT/crates/srx-mobile/include"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[mobile v$VERSION] Dry-run plan (Universal Phone + Tablet):"
  echo "  - Apple (iOS/iPadOS): cargo build --release --target aarch64-apple-ios and aarch64-apple-ios-sim -p srx-mobile"
  echo "  - XCFramework with -headers $HEADERS_DIR (srx_mobile.h + module.modulemap) -> sharbh-apple-mobile-xcframework-v$VERSION.zip"
  echo "  - Android (Phone/Tablet): cargo ndk -P 26 (-t arm64-v8a -t x86_64) build --release -p srx-mobile (16 KB ELF align)"
  echo "  - Verify ELF LOAD p_align >= 16384 (drops legacy armeabi-v7a) -> sharbh-android-jniLibs-v$VERSION.tar.gz"
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srx-mobile" ]; then
  echo "ERROR: Runtime crate crates/srx-mobile not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"
built_any=0

if [ "$(uname -s)" = "Darwin" ]; then
  command -v xcodebuild >/dev/null 2>&1 || { echo "ERROR: xcodebuild not found on macOS." >&2; exit 1; }
  command -v zip >/dev/null 2>&1 || { echo "ERROR: zip not found." >&2; exit 1; }
  cargo build --release --target aarch64-apple-ios -p srx-mobile
  cargo build --release --target aarch64-apple-ios-sim -p srx-mobile
  rm -rf "$OUT_DIR/SrxMobile.xcframework"
  xcodebuild -create-xcframework \
    -library "$REPO_ROOT/target/aarch64-apple-ios/release/libsrx_mobile.a" \
    -headers "$HEADERS_DIR" \
    -library "$REPO_ROOT/target/aarch64-apple-ios-sim/release/libsrx_mobile.a" \
    -headers "$HEADERS_DIR" \
    -output "$OUT_DIR/SrxMobile.xcframework"
  (cd "$OUT_DIR" && zip -qry "sharbh-apple-mobile-xcframework-v$VERSION.zip" "SrxMobile.xcframework")
  rm -rf "$OUT_DIR/SrxMobile.xcframework"
  built_any=1
fi

if command -v cargo-ndk >/dev/null 2>&1; then
  rm -rf "$OUT_DIR/android-jniLibs"
  RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384" \
    cargo ndk -P 26 -t arm64-v8a -t x86_64 -o "$OUT_DIR/android-jniLibs" build --release -p srx-mobile
  if command -v llvm-readelf >/dev/null 2>&1; then
    for so in "$OUT_DIR/android-jniLibs/"*/*.so; do
      [ -f "$so" ] || continue
      llvm-readelf -l "$so" | grep -E "LOAD.*0x4000|LOAD.*align 2\*\*14" >/dev/null || {
        echo "ERROR: $so lacks 16 KB ELF LOAD alignment." >&2
        exit 1
      }
    done
  fi
  tar -czf "$OUT_DIR/sharbh-android-jniLibs-v$VERSION.tar.gz" -C "$OUT_DIR/android-jniLibs" .
  rm -rf "$OUT_DIR/android-jniLibs"
  built_any=1
fi

if [ "$built_any" -eq 0 ]; then
  echo "ERROR: Neither xcodebuild (macOS) nor cargo-ndk found. Cannot build mobile targets." >&2
  exit 1
fi
