#!/usr/bin/env bash
set -euo pipefail

# Sharbh parallel workflow wrapper (Bash 3.2+ compatible).
# Prefers an installed binary under ~/.local/bin or ~/.cargo/bin to avoid cargo run locks.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

prebuilt_is_fresh() {
  local bin="$1"
  local crate_dir="$2"
  [ -x "$bin" ] || return 1
  [ "$crate_dir/Cargo.toml" -nt "$bin" ] && return 1
  if find "$crate_dir/src" -type f -name '*.rs' -newer "$bin" 2>/dev/null | grep -q .; then
    return 1
  fi
  return 0
}

if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
  if prebuilt_is_fresh "${HOME:-}/.local/bin/srx-flow" "$REPO_ROOT/crates/srx-flow"; then
    exec "$HOME/.local/bin/srx-flow" "$@"
  elif prebuilt_is_fresh "${HOME:-}/.cargo/bin/srx-flow" "$REPO_ROOT/crates/srx-flow"; then
    exec "$HOME/.cargo/bin/srx-flow" "$@"
  fi
fi

cd "$REPO_ROOT"
exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-flow/Cargo.toml" -- "$@"
