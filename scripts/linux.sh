#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh GUI and daemon for Linux (x86_64 and aarch64): .deb, .rpm, .AppImage, .tar.zst.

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

TARGETS="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[linux v$VERSION] Dry-run plan:"
  for t in $TARGETS; do
    echo "  - cargo build --release --target $t -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui"
    echo "  - cargo deb -> $OUT_DIR/sharbh-v$VERSION-$t.deb"
    echo "  - cargo generate-rpm -> $OUT_DIR/sharbh-v$VERSION-$t.rpm"
    echo "  - appimagetool (with design/assets/mark.svg + sharbh.desktop) -> $OUT_DIR/Sharbh-v$VERSION-$t.AppImage"
    echo "  - tar --zstd -> $OUT_DIR/sharbh-v$VERSION-$t.tar.zst"
  done
  exit 0
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

for tool in cargo zstd; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Missing tool: $tool" >&2; exit 1; }
done

mkdir -p "$OUT_DIR"

for t in $TARGETS; do
  cargo build --release --target "$t" -p ade-ui -p ade-daemon -p ade-pty-shim -p ade -p ade-tui
  if command -v cargo-deb >/dev/null 2>&1; then
    cargo deb --target "$t" --output "$OUT_DIR/sharbh-v$VERSION-$t.deb"
  fi
  if command -v cargo-generate-rpm >/dev/null 2>&1; then
    cargo generate-rpm --target "$t" --output "$OUT_DIR/sharbh-v$VERSION-$t.rpm"
  fi

  APPDIR="$OUT_DIR/Sharbh-$t.AppDir"
  rm -rf "$APPDIR"
  mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/icons/hicolor/scalable/apps"
  for bin in ade-ui ade-daemon ade-pty-shim ade ade-tui; do
    cp "$REPO_ROOT/target/$t/release/$bin" "$APPDIR/usr/bin/"
  done
  cp "$REPO_ROOT/design/assets/mark.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/sharbh.svg"
  cp "$REPO_ROOT/design/assets/mark.svg" "$APPDIR/sharbh.svg"
  cat > "$APPDIR/sharbh.desktop" <<EOF
[Desktop Entry]
Name=Sharbh
Comment=Modular pure-Rust Agentic Development Environment
Exec=ade-ui
Icon=sharbh
Type=Application
Categories=Development;IDE;
EOF
  if command -v appimagetool >/dev/null 2>&1; then
    appimagetool "$APPDIR" "$OUT_DIR/Sharbh-v$VERSION-$t.AppImage"
  fi
  tar -C "$APPDIR/usr/bin" -cf - . | zstd -19 -o "$OUT_DIR/sharbh-v$VERSION-$t.tar.zst"
  rm -rf "$APPDIR"
done
