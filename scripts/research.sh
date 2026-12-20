#!/usr/bin/env bash
set -euo pipefail

# Sharbh academic research engine wrapper (Bash 3.2+ compatible).
# Delegates to the zero-dependency pure-Rust crates/srx-research tool.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

cd "$REPO_ROOT"

if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
  if [ -x "${HOME:-}/.local/bin/srx-research" ]; then
    exec "$HOME/.local/bin/srx-research" "$@"
  elif [ -x "${HOME:-}/.cargo/bin/srx-research" ]; then
    exec "$HOME/.cargo/bin/srx-research" "$@"
  fi
fi

exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-research/Cargo.toml" -- "$@"
