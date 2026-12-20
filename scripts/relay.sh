#!/usr/bin/env bash
set -euo pipefail

# Package v0.1.0 (0E) self-hosted srx-relay (serve + lazy bridge; optional v0.4.0 blind mailboxes).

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
  echo "[relay v$VERSION] Dry-run plan:"
  echo "  - cargo build --release -p srx-relay"
  echo "  - Bundle srx-relay, LICENSE, NOTICE, and sample srx-relay.toml -> $OUT_DIR/sharbh-relay-v$VERSION.tar.gz"
  echo "  - Emit $OUT_DIR/Containerfile.relay"
  exit 0
fi

if [ ! -d "$REPO_ROOT/crates/srx-relay" ]; then
  echo "ERROR: Runtime crate crates/srx-relay not found yet (v0.0.1 design hold). Use --dry-run." >&2
  exit 1
fi

command -v cargo >/dev/null 2>&1 || { echo "ERROR: cargo not found." >&2; exit 1; }
mkdir -p "$OUT_DIR"
cargo build --release -p srx-relay

stage="$OUT_DIR/stage-relay"
rm -rf "$stage"
mkdir -p "$stage"
cp "$REPO_ROOT/target/release/srx-relay" "$stage/"
cp "$REPO_ROOT/LICENSE" "$REPO_ROOT/NOTICE" "$stage/"
cat > "$stage/srx-relay.toml" <<EOF
config_version = 1
listen_addr = "0.0.0.0:443"
max_client_hello_bytes = 4096
handshake_timeout_ms = 2000
max_streams_per_tenant = 32
max_bandwidth_mbps = 50
mailbox_ttl_days = 14
EOF

tar -czf "$OUT_DIR/sharbh-relay-v$VERSION.tar.gz" -C "$stage" .
rm -rf "$stage"

cat > "$OUT_DIR/Containerfile.relay" <<EOF
FROM gcr.io/distroless/cc-debian12:nonroot
LABEL org.opencontainers.image.title="Sharbh Relay"
LABEL org.opencontainers.image.version="$VERSION"
LABEL org.opencontainers.image.licenses="MIT"
COPY srx-relay /usr/local/bin/srx-relay
COPY srx-relay.toml /etc/srx/srx-relay.toml
EXPOSE 443
ENTRYPOINT ["/usr/local/bin/srx-relay", "--config", "/etc/srx/srx-relay.toml"]
EOF
