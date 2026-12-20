#!/usr/bin/env bash
set -euo pipefail

# Sharbh feature, pain-point, and request tracker wrapper (Bash 3.2+ compatible).
# Delegates to the zero-dependency pure-Rust crates/srx-track tool.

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

cd "$REPO_ROOT"

if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
  if prebuilt_is_fresh "${HOME:-}/.local/bin/srx-track" "$REPO_ROOT/crates/srx-track"; then
    exec "$HOME/.local/bin/srx-track" "$@"
  elif prebuilt_is_fresh "${HOME:-}/.cargo/bin/srx-track" "$REPO_ROOT/crates/srx-track"; then
    exec "$HOME/.cargo/bin/srx-track" "$@"
  fi
fi

# Prefer workspace invocation when srx-track is a root workspace member;
# otherwise invoke via --manifest-path so sibling scaffolding never blocks it.
if awk '/^members[[:space:]]*=/,/\]/' "$REPO_ROOT/Cargo.toml" 2>/dev/null | grep -q '"crates/srx-track"'; then
  exec cargo run --quiet -p srx-track -- "$@"
else
  exec cargo run --quiet --manifest-path "$REPO_ROOT/crates/srx-track/Cargo.toml" -- "$@"
fi
