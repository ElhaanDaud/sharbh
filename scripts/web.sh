#!/usr/bin/env bash
set -euo pipefail

# Package Sharbh Web thin client (Rust wasm32-unknown-unknown + OCI Containerfile).

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION="$(tr -d ' \t\r\n' < "$REPO_ROOT/VERSION")"
OUT_DIR="$REPO_ROOT/dist/v$VERSION"
STAGE_DIR=""
DRY_RUN=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --out) OUT_DIR="${2:-}"; shift 2 ;;
    --stage-dir)
      STAGE_DIR="${2:-}"
      [ -n "$STAGE_DIR" ] || { echo "ERROR: --stage-dir requires a path." >&2; exit 1; }
      shift 2
      ;;
    --dry-run) DRY_RUN=1; shift ;;
    *) echo "ERROR: Unknown argument: $1" >&2; exit 1 ;;
  esac
done

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[web v$VERSION] Dry-run plan:"
  echo "  - Assert zero excluded GPU compilers (wgpu, naga, vello) via cargo tree --prefix none -p srx-web --target wasm32-unknown-unknown -e normal"
  echo "  - cargo build --release --target wasm32-unknown-unknown -p srx-web"
  echo "  - Bundle via trunk or wasm-bindgen, then run wasm-opt -Oz (Binaryen >= 119 flags) on both paths"
  echo "  - Enforce <= 2.0 MiB (2,097,152 B) gzip hard cap (<= 1.5 MiB / 1,572,864 B warning target) on *.wasm, *.js, and *.html separately from static assets"
  if [ -n "$STAGE_DIR" ]; then
    echo "  - Stage output into $STAGE_DIR without asset copies, tarball, Containerfile, or stage cleanup"
  else
    echo "  - Include index.html (if present), LICENSE, NOTICE, and brand/assets/{mark.svg,mono.svg,icon.jpg}"
    echo "  - Emit $OUT_DIR/sharbh-web-v$VERSION.tar.gz and runnable srx web serve $OUT_DIR/Containerfile"
  fi
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srx-web" ]; then
  echo "ERROR: Runtime crate crates/srx-web not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
if cargo tree --prefix none -p srx-web --target wasm32-unknown-unknown -e normal | grep -Eq '^(wgpu|naga|vello) '; then
  echo "ERROR: srx-web must not depend on wgpu, naga, or vello." >&2
  exit 1
fi

if [ -n "$STAGE_DIR" ]; then
  stage="$STAGE_DIR"
  rm -rf "$stage"
  mkdir -p "$stage"
else
  mkdir -p "$OUT_DIR"
  stage="$OUT_DIR/stage-web"
  rm -rf "$stage"
  mkdir -p "$stage/assets"
fi

if command -v trunk >/dev/null 2>&1; then
  trunk build --release --dist "$stage"
else
  command -v wasm-bindgen >/dev/null 2>&1 || { echo "ERROR: Neither trunk nor wasm-bindgen found." >&2; exit 1; }
  cargo build --release --target wasm32-unknown-unknown -p srx-web
  wasm-bindgen "$REPO_ROOT/target/wasm32-unknown-unknown/release/srx_web.wasm" --out-dir "$stage" --target web
fi

if command -v wasm-opt >/dev/null 2>&1; then
  for wasm_file in "$stage"/*.wasm; do
    [ -f "$wasm_file" ] || continue
    wasm-opt -Oz \
      --enable-bulk-memory \
      --enable-nontrapping-float-to-int \
      --enable-sign-ext \
      --enable-mutable-globals \
      -o "$wasm_file" "$wasm_file"
  done
fi

if [ -f "$REPO_ROOT/crates/srx-web/index.html" ] && [ ! -f "$stage/index.html" ]; then
  cp "$REPO_ROOT/crates/srx-web/index.html" "$stage/"
fi

payload_files=()
for ext in wasm js html; do
  for f in "$stage"/*."$ext"; do
    [ -f "$f" ] && payload_files+=("$f")
  done
done
if [ "${#payload_files[@]}" -eq 0 ]; then
  echo "ERROR: No *.wasm, *.js, or *.html payload files produced in $stage." >&2
  exit 1
fi
payload_bytes="$(cat "${payload_files[@]}" | gzip -9 -c | wc -c | tr -d ' ')"
if [ "$payload_bytes" -gt 2097152 ]; then
  echo "ERROR: srx-web gzip payload ($payload_bytes B) exceeds 2.0 MiB (2,097,152 B) hard cap." >&2
  exit 1
elif [ "$payload_bytes" -gt 1572864 ]; then
  echo "WARNING: srx-web gzip payload ($payload_bytes B) exceeds 1.5 MiB (1,572,864 B) target." >&2
fi

if [ -n "$STAGE_DIR" ]; then
  exit 0
fi

cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$stage/"
cp "$REPO_ROOT/brand/assets/mark.svg" "$REPO_ROOT/brand/assets/mono.svg" "$REPO_ROOT/brand/assets/icon.jpg" "$stage/assets/"
tar -czf "$OUT_DIR/sharbh-web-v$VERSION.tar.gz" -C "$stage" .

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
