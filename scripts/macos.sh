#!/usr/bin/env bash
set -euo pipefail

# Package macOS Universal (arm64 + x86_64) Sharbh.app, .dmg, and .pkg.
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

APP_DIR="$OUT_DIR/Sharbh.app"
DMG_PATH="$OUT_DIR/sharbh-v$VERSION-macos-universal.dmg"
PKG_PATH="$OUT_DIR/sharbh-v$VERSION-macos-universal.pkg"
DESKTOP_BINS="srxd srx-proxy srx-jail srx-ui srx-pty srx srx-tui srx-agent srx-llm srx-index srx-verify srx-oracle srx-lint srx-relay"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[macos v$VERSION] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
  echo "  - Pass 1 (arm64 + x86_64): cargo build --release -p srxd --no-default-features"
  echo "  - Pass 2 (arm64 + x86_64): cargo build --release -p srx-sandbox --bins --features proxy,jail"
  echo "  - Pass 3 (arm64 + x86_64): cargo build --release -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
  echo "  - Combine with lipo -> universal binaries ($DESKTOP_BINS)"
  echo "  - Generate Sharbh.icns from design/assets/icon.jpg via sips -s format png + iconutil"
  echo "  - Assemble $APP_DIR with Info.plist CFBundleShortVersionString=$VERSION"
  echo "  - Optional inside-out codesign --options runtime --timestamp (no --deep; APPLE_SIGN_IDENTITY) and notarytool (APPLE_NOTARY_PROFILE)"
  echo "  - Build $DMG_PATH via hdiutil"
  echo "  - Build $PKG_PATH via pkgbuild"
  exit 0
fi

if [ "$(uname -s)" != "Darwin" ]; then
  echo "ERROR: macOS packaging requires a macOS host." >&2
  exit 1
fi
if [ ! -d "$REPO_ROOT/crates/srxd" ]; then
  echo "ERROR: Runtime crate crates/srxd not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

for tool in cargo lipo sips iconutil hdiutil pkgbuild; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Missing tool: $tool" >&2; exit 1; }
done

mkdir -p "$OUT_DIR" "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  # Pass 1: immutable daemon without sandbox proxy/kdf feature unification.
  cargo build --release --target "$t" -p srxd --no-default-features
  # Pass 2: isolated proxy and single-threaded jail trampoline binaries.
  cargo build --release --target "$t" -p srx-sandbox --bins --features proxy,jail
  # Pass 3: GUI desktop, relay, verify, index, oracle, and v0.1.0 runtime binaries (excludes dev/CI srx-drive; v0.2.0 expands to 16).
  cargo build --release --target "$t" -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay
done

for bin in $DESKTOP_BINS; do
  lipo -create \
    "$REPO_ROOT/target/aarch64-apple-darwin/release/$bin" \
    "$REPO_ROOT/target/x86_64-apple-darwin/release/$bin" \
    -output "$APP_DIR/Contents/MacOS/$bin"
done

ICONSET="$OUT_DIR/Sharbh.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for sz in 16 32 128 256 512; do
  sips -s format png -z "$sz" "$sz" "$REPO_ROOT/design/assets/icon.jpg" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
  dbl=$((sz * 2))
  sips -s format png -z "$dbl" "$dbl" "$REPO_ROOT/design/assets/icon.jpg" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/Sharbh.icns"
rm -rf "$ICONSET"

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Sharbh</string>
  <key>CFBundleIdentifier</key><string>dev.sharbh.srx</string>
  <key>CFBundleExecutable</key><string>srx-ui</string>
  <key>CFBundleIconFile</key><string>Sharbh</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

# Sign inside-out with hardened runtime and timestamp (never pass --deep).
if [ -n "${APPLE_SIGN_IDENTITY:-}" ]; then
  for bin in "$APP_DIR/Contents/MacOS/"*; do
    [ -f "$bin" ] || continue
    codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$bin"
  done
  codesign --force --options runtime --timestamp --sign "$APPLE_SIGN_IDENTITY" "$APP_DIR"
fi

hdiutil create -volname "Sharbh" -srcfolder "$APP_DIR" -ov -format UDZO "$DMG_PATH"
pkgbuild --root "$APP_DIR" --install-location /Applications/Sharbh.app --identifier dev.sharbh.srx --version "$VERSION" "$PKG_PATH"

if [ -n "${APPLE_NOTARY_PROFILE:-}" ]; then
  xcrun notarytool submit "$DMG_PATH" --keychain-profile "$APPLE_NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG_PATH"
fi
