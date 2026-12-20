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
  echo "  - Bundle via trunk or wasm-bindgen + wasm-opt -Oz (Binaryen >= 119 flags)"
  echo "  - Enforce < 8,388,608 B gzip hard cap (<= 2.5 MB warning target)"
  echo "  - Include index.html (if present), LICENSE, NOTICE, and design/assets/{mark.svg,mono.svg,icon.jpg}"
  echo "  - Emit $OUT_DIR/sharbh-web-v$VERSION.tar.gz and runnable srx web serve $OUT_DIR/Containerfile"
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srx-web" ]; then
  echo "ERROR: Runtime crate crates/srx-web not found yet (v0.0.1 design hold). Use --dry-run." >&2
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
    wasm-opt -Oz \
      --enable-bulk-memory \
      --enable-nontrapping-float-to-int \
      --enable-sign-ext \
      --enable-mutable-globals \
      -o "$stage/srx_web_bg.wasm" "$stage/srx_web_bg.wasm"
  fi
fi

if [ -f "$REPO_ROOT/crates/srx-web/index.html" ]; then
  cp "$REPO_ROOT/crates/srx-web/index.html" "$stage/"
fi
cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$stage/"
cp "$REPO_ROOT/design/assets/mark.svg" "$REPO_ROOT/design/assets/mono.svg" "$REPO_ROOT/design/assets/icon.jpg" "$stage/assets/"
tar -czf "$OUT_DIR/sharbh-web-v$VERSION.tar.gz" -C "$stage" .

archive_bytes="$(wc -c < "$OUT_DIR/sharbh-web-v$VERSION.tar.gz" | tr -d ' ')"
if [ "$archive_bytes" -ge 8388608 ]; then
  echo "ERROR: srx-web gzip bundle ($archive_bytes B) exceeds 8 MB CI cap." >&2
  exit 1
elif [ "$archive_bytes" -gt 2621440 ]; then
  echo "WARNING: srx-web gzip bundle ($archive_bytes B) exceeds 2.5 MB target." >&2
fi

cat > "$OUT_DIR/Containerfile" <<EOF
FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.title="Sharbh Web"
LABEL org.opencontainers.image.version="$VERSION"
LABEL org.opencontainers.image.licenses="MIT"
COPY srx /usr/local/bin/srx
COPY web /srv/sharbh-web
EXPOSE 8443
ENTRYPOINT ["/usr/local/bin/srx", "web", "serve", "--root", "/srv/sharbh-web"]
EOF

rm -rf "$stage"
