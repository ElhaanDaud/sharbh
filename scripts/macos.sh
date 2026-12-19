#!/usr/bin/env bash
set -euo pipefail

# Package macOS Universal (arm64 + x86_64) Sharbh.app, .dmg, and .pkg.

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

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[macos v$VERSION] Dry-run plan:"
  echo "  - Build arm64 + x86_64 release binaries (ade-ui, ade-daemon, ade-pty-shim, ade, ade-tui)"
  echo "  - Combine with lipo -> universal binaries"
  echo "  - Generate Sharbh.icns from design/assets/icon.jpg via sips + iconutil"
  echo "  - Assemble $APP_DIR with Info.plist CFBundleShortVersionString=$VERSION"
  echo "  - Optional codesign (APPLE_SIGN_IDENTITY) and notarytool (APPLE_NOTARY_PROFILE)"
  echo "  - Build $DMG_PATH via hdiutil"
  echo "  - Build $PKG_PATH via pkgbuild"
  exit 0
fi

if [ "$(uname -s)" != "Darwin" ]; then
  echo "ERROR: macOS packaging requires a macOS host." >&2
  exit 1
fi
if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

for tool in cargo lipo sips iconutil hdiutil pkgbuild; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Missing tool: $tool" >&2; exit 1; }
done

mkdir -p "$OUT_DIR" "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

for t in aarch64-apple-darwin x86_64-apple-darwin; do
  cargo build --release --target "$t" -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui
done

for bin in ade-ui ade-daemon ade-pty-shim ade ade-tui; do
  lipo -create \
    "$REPO_ROOT/target/aarch64-apple-darwin/release/$bin" \
    "$REPO_ROOT/target/x86_64-apple-darwin/release/$bin" \
    -output "$APP_DIR/Contents/MacOS/$bin"
done

ICONSET="$OUT_DIR/Sharbh.iconset"
rm -rf "$ICONSET"
mkdir -p "$ICONSET"
for sz in 16 32 128 256 512; do
  sips -z "$sz" "$sz" "$REPO_ROOT/design/assets/icon.jpg" --out "$ICONSET/icon_${sz}x${sz}.png" >/dev/null
  dbl=$((sz * 2))
  sips -z "$dbl" "$dbl" "$REPO_ROOT/design/assets/icon.jpg" --out "$ICONSET/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET" -o "$APP_DIR/Contents/Resources/Sharbh.icns"
rm -rf "$ICONSET"

cat > "$APP_DIR/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Sharbh</string>
  <key>CFBundleIdentifier</key><string>dev.sharbh.ade</string>
  <key>CFBundleExecutable</key><string>ade-ui</string>
  <key>CFBundleIconFile</key><string>Sharbh</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
EOF

if [ -n "${APPLE_SIGN_IDENTITY:-}" ]; then
  codesign --force --deep --options runtime --sign "$APPLE_SIGN_IDENTITY" "$APP_DIR"
fi

hdiutil create -volname "Sharbh" -srcfolder "$APP_DIR" -ov -format UDZO "$DMG_PATH"
pkgbuild --root "$APP_DIR" --install-location /Applications/Sharbh.app --identifier dev.sharbh.ade --version "$VERSION" "$PKG_PATH"

if [ -n "${APPLE_NOTARY_PROFILE:-}" ]; then
  xcrun notarytool submit "$DMG_PATH" --keychain-profile "$APPLE_NOTARY_PROFILE" --wait
  xcrun stapler staple "$DMG_PATH"
fi
