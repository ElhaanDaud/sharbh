#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh Web thin client (Rust wasm32-unknown-unknown + OCI Containerfile).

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
  echo "[web v$VERSION] Dry-run plan:"
  echo "  - cargo build --release --target wasm32-unknown-unknown -p srx-web"
  echo "  - Bundle via trunk or wasm-bindgen + optional wasm-opt -Oz"
  echo "  - Include design/assets/mark.svg, design/assets/mono.svg, and design/assets/icon.jpg"
  echo "  - Emit $OUT_DIR/sharbh-web-v$VERSION.tar.gz and $OUT_DIR/Containerfile"
  exit 0
fi

if [ ! -f "$REPO_ROOT/Cargo.toml" ]; then
  echo "ERROR: Workspace Cargo.toml not found yet (Full Vision Induction). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"

stage="$OUT_DIR/stage-web"
rm -rf "$stage"
mkdir -p "$stage/assets"

if command -v trunk >/dev/null 2>&1; then
  trunk build --release --dist "$stage"
else
  command -v wasm-bindgen >/dev/null 2>&1 || { echo "ERROR: Neither trunk nor wasm-bindgen found." >&2; exit 1; }
  cargo build --release --target wasm32-unknown-unknown -p srx-web
  wasm-bindgen "$REPO_ROOT/target/wasm32-unknown-unknown/release/srx_web.wasm" --out-dir "$stage" --target web
  if command -v wasm-opt >/dev/null 2>&1; then
    wasm-opt -Oz -o "$stage/srx_web_bg.wasm" "$stage/srx_web_bg.wasm"
  fi
fi

cp "$REPO_ROOT/design/assets/mark.svg" "$REPO_ROOT/design/assets/mono.svg" "$REPO_ROOT/design/assets/icon.jpg" "$stage/assets/"
tar -czf "$OUT_DIR/sharbh-web-v$VERSION.tar.gz" -C "$stage" .

cat > "$OUT_DIR/Containerfile" <<EOF
FROM scratch
LABEL org.opencontainers.image.title="Sharbh Web"
LABEL org.opencontainers.image.version="$VERSION"
LABEL org.opencontainers.image.licenses="MIT"
COPY . /srv/sharbh-web
EOF

rm -rf "$stage"
