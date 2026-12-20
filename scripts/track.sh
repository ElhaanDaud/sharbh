#!/usr/bin/env bash
set -euo pipefail

# Sharbh feature, pain-point, and request tracker wrapper (Bash 3.2+ compatible).
# Delegates to the zero-dependency pure-Rust crates/srx-track tool.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

cd "$REPO_ROOT"

if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
  if [ -x "${HOME:-}/.local/bin/srx-track" ]; then
    exec "$HOME/.local/bin/srx-track" "$@"
  elif [ -x "${HOME:-}/.cargo/bin/srx-track" ]; then
    exec "$HOME/.cargo/bin/srx-track" "$@"
  fi
fi

# Prefer workspace invocation when srx-track is a root workspace member;
# otherwise invoke via --manifest-path so sibling scaffolding never blocks it.
if grep -q '"crates/srx-track"' "$REPO_ROOT/Cargo.toml" 2>/dev/null; then
  exec cargo run --quiet -p srx-track -- "$@"
else
  exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-track/Cargo.toml" -- "$@"
fi
