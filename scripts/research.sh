#!/usr/bin/env bash
set -euo pipefail

# Sharbh academic research engine wrapper (Bash 3.2+ compatible).
# Delegates to the zero-dependency pure-Rust crates/srx-research tool.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

cd "$REPO_ROOT"

if grep -q '"crates/srx-research"' "$REPO_ROOT/Cargo.toml" 2>/dev/null; then
  exec cargo run --quiet -p srx-research -- "$@"
else
  exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-research/Cargo.toml" -- "$@"
fi
