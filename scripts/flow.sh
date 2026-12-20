#!/usr/bin/env bash
set -euo pipefail

# Sharbh parallel workflow wrapper (Bash 3.2+ compatible).
# Prefers an installed binary under ~/.local/bin or ~/.cargo/bin to avoid cargo run locks.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
  if [ -x "${HOME:-}/.local/bin/srx-flow" ]; then
    exec "$HOME/.local/bin/srx-flow" "$@"
  elif [ -x "${HOME:-}/.cargo/bin/srx-flow" ]; then
    exec "$HOME/.cargo/bin/srx-flow" "$@"
  fi
fi

cd "$REPO_ROOT"
exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-flow/Cargo.toml" -- "$@"
