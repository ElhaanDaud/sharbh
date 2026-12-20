#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh GUI and daemon for Linux (x86_64 and aarch64): .deb, .rpm, .AppImage, .tar.zst.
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

TARGETS="x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu"
DESKTOP_BINS="srxd srx-proxy srx-jail srx-ui srx-pty srx srx-tui srx-agent srx-llm srx-index srx-verify srx-oracle srx-lint srx-relay"

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[linux v$VERSION] Dry-run plan (3 isolated builds, 14 v0.1.0 binaries, excluding srx-drive; v0.2.0 expands to 16):"
  for t in $TARGETS; do
    echo "  - Target $t:"
    echo "      Pass 1: cargo build --release --target $t -p srxd --no-default-features"
    echo "      Pass 2: cargo build --release --target $t -p srx-sandbox --bins --features proxy,jail"
    echo "      Pass 3: cargo build --release --target $t -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay"
    echo "      Verify native ldd excludes libwebkit*, libgtk*, libssl* and GLIBC <= 2.35"
    echo "      cargo deb -> $OUT_DIR/sharbh-v$VERSION-$t.deb"
    echo "      cargo generate-rpm -> $OUT_DIR/sharbh-v$VERSION-$t.rpm"
    echo "      appimagetool (with design/assets/mark.svg + sharbh.desktop) -> $OUT_DIR/Sharbh-v$VERSION-$t.AppImage"
    echo "      tar --zstd ($DESKTOP_BINS) -> $OUT_DIR/sharbh-v$VERSION-$t.tar.zst"
  done
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srxd" ]; then
  echo "ERROR: Runtime crate crates/srxd not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

for tool in cargo zstd; do
  command -v "$tool" >/dev/null 2>&1 || { echo "ERROR: Missing tool: $tool" >&2; exit 1; }
done

mkdir -p "$OUT_DIR"

HOST_ARCH="$(uname -m)"

for t in $TARGETS; do
  # Pass 1: immutable daemon without sandbox proxy/kdf feature unification.
  cargo build --release --target "$t" -p srxd --no-default-features
  # Pass 2: isolated proxy and single-threaded jail trampoline binaries.
  cargo build --release --target "$t" -p srx-sandbox --bins --features proxy,jail
  # Pass 3: GUI desktop, relay, verify, index, oracle, and v0.1.0 runtime binaries (excludes dev/CI srx-drive; v0.2.0 expands to 16).
  cargo build --release --target "$t" -p srx-ui -p srx-pty -p srx -p srx-tui -p srx-agent -p srx-llm -p srx-index -p srx-verify -p srx-oracle -p srx-lint -p srx-relay

  APPDIR="$OUT_DIR/Sharbh-$t.AppDir"
  rm -rf "$APPDIR"
  mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/icons/hicolor/scalable/apps"
  for bin in $DESKTOP_BINS; do
    cp "$REPO_ROOT/target/$t/release/$bin" "$APPDIR/usr/bin/"
  done

  TARGET_ARCH="${t%%-*}"
  if [ "$(uname -s)" = "Linux" ] && [ "$TARGET_ARCH" = "$HOST_ARCH" ]; then
    if command -v ldd >/dev/null 2>&1; then
      if ldd "$APPDIR/usr/bin/srx-ui" | grep -E 'libwebkit|libgtk|libssl' >/dev/null 2>&1; then
        echo "ERROR: srx-ui links forbidden library (libwebkit*, libgtk*, or libssl*)." >&2
        exit 1
      fi
    fi
    if command -v objdump >/dev/null 2>&1; then
      bad_glibc="$(objdump -T "$APPDIR/usr/bin/srx-ui" | grep -oE 'GLIBC_[0-9]+\.[0-9]+' | sort -u | awk -F'[_.]' '$2 > 2 || ($2 == 2 && $3 > 35) { print }' || true)"
      if [ -n "$bad_glibc" ]; then
        echo "ERROR: srx-ui exceeds GLIBC 2.35 floor: $bad_glibc" >&2
        exit 1
      fi
    fi
  fi

  if command -v cargo-deb >/dev/null 2>&1; then
    cargo deb --target "$t" --output "$OUT_DIR/sharbh-v$VERSION-$t.deb"
  fi
  if command -v cargo-generate-rpm >/dev/null 2>&1; then
    cargo generate-rpm --target "$t" --output "$OUT_DIR/sharbh-v$VERSION-$t.rpm"
  fi

  cp "$REPO_ROOT/design/assets/mark.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/sharbh.svg"
  cp "$REPO_ROOT/design/assets/mark.svg" "$APPDIR/sharbh.svg"
  cat > "$APPDIR/sharbh.desktop" <<EOF
[Desktop Entry]
Name=Sharbh
Comment=Modular pure-Rust Agentic Development Environment
Exec=srx-ui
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
