#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh TV 10-foot wallboard apps:
# - Kiosk: srx-ui (--kiosk-tv) + wasm32 srx-web (?mode=tv)
# - Android TV Leanback: libsrx_mobile.so (16 KB ELF, -P 26, arm64-v8a + x86_64)
# - Apple tvOS: gated on rustc >= 1.95.0 (Tier 2 promotion)

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION="$(tr -d ' \t\r\n' < "$REPO_ROOT/VERSION")"
OUT_DIR="$REPO_ROOT/dist/v$VERSION"
DRY_RUN=0
REQUIRE_TVOS=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out) OUT_DIR="${2:-}"; shift 2 ;;
    --dry-run) DRY_RUN=1; shift ;;
    --require-tvos) REQUIRE_TVOS=1; shift ;;
    *) echo "ERROR: Unknown argument: $1" >&2; exit 1 ;;
  esac
done

HEADERS_DIR="$REPO_ROOT/crates/srx-mobile/include"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[tv v$VERSION] Dry-run plan:"
  echo "  - tvOS (gated rustc >= 1.95.0): cargo build --release --target aarch64-apple-tvos and -sim -p srx-mobile -> sharbh-tvos-xcframework-v$VERSION.zip"
  echo "  - Android TV: cargo ndk -P 26 (-t arm64-v8a -t x86_64) build --release -p srx-mobile (16 KB ELF) -> sharbh-android-tv-jniLibs-v$VERSION.tar.gz"
  echo "  - Kiosk TV: cargo build --release -p srx-ui + wasm32-unknown-unknown -p srx-web -> sharbh-tv-kiosk-v$VERSION.tar.gz"
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srx-mobile" ]; then
  echo "ERROR: Runtime crate crates/srx-mobile not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
command -v rustc >/dev/null 2>&1 || { echo "ERROR: rustc not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

rustc_ver="$(rustc --version | awk '{print $2}')"
rustc_minor="$(printf '%s' "$rustc_ver" | awk -F. '{print $2}')"

if [ "$(uname -s)" = "Darwin" ] && command -v xcodebuild >/dev/null 2>&1; then
  if [ "$rustc_minor" -ge 95 ]; then
    cargo build --release --target aarch64-apple-tvos -p srx-mobile
    cargo build --release --target aarch64-apple-tvos-sim -p srx-mobile
    rm -rf "$OUT_DIR/SrxTv.xcframework"
    xcodebuild -create-xcframework \
      -library "$REPO_ROOT/target/aarch64-apple-tvos/release/libsrx_mobile.a" \
      -headers "$HEADERS_DIR" \
      -library "$REPO_ROOT/target/aarch64-apple-tvos-sim/release/libsrx_mobile.a" \
      -headers "$HEADERS_DIR" \
      -output "$OUT_DIR/SrxTv.xcframework"
    (cd "$OUT_DIR" && zip -qry "sharbh-tvos-xcframework-v$VERSION.zip" "SrxTv.xcframework")
    rm -rf "$OUT_DIR/SrxTv.xcframework"
  elif [ "$REQUIRE_TVOS" -eq 1 ]; then
    echo "ERROR: Apple tvOS Tier 2 requires rustc >= 1.95.0 (found $rustc_ver)." >&2
    exit 1
  else
    echo "NOTE: Skipping Apple tvOS (Tier 2 requires rustc >= 1.95.0; found $rustc_ver)."
  fi
fi

if command -v cargo-ndk >/dev/null 2>&1; then
  rm -rf "$OUT_DIR/android-tv-jniLibs"
  RUSTFLAGS="${RUSTFLAGS:-} -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384" \
    cargo ndk -P 26 -t arm64-v8a -t x86_64 -o "$OUT_DIR/android-tv-jniLibs" build --release -p srx-mobile
  tar -czf "$OUT_DIR/sharbh-android-tv-jniLibs-v$VERSION.tar.gz" -C "$OUT_DIR/android-tv-jniLibs" .
  rm -rf "$OUT_DIR/android-tv-jniLibs"
fi

cargo build --release -p srx-ui
cargo build --release --target wasm32-unknown-unknown -p srx-web
command -v wasm-bindgen >/dev/null 2>&1 || { echo "ERROR: wasm-bindgen not found." >&2; exit 1; }

stage="$OUT_DIR/stage-tv-kiosk"
rm -rf "$stage"
mkdir -p "$stage/web"
cp "$REPO_ROOT/target/release/srx-ui" "$stage/"
wasm-bindgen "$REPO_ROOT/target/wasm32-unknown-unknown/release/srx_web.wasm" --out-dir "$stage/web" --target web
cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$REPO_ROOT/README.md" "$stage/"
tar -czf "$OUT_DIR/sharbh-tv-kiosk-v$VERSION.tar.gz" -C "$stage" .
rm -rf "$stage"
