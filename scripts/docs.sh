#!/usr/bin/env bash
set -euo pipefail

# Sharbh documentation sync and validation wrapper (Bash 3.2+ compatible).
# Delegates to the standalone zero-dependency crates/srx-docgen package.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
MANIFEST="$REPO_ROOT/crates/srx-docgen/Cargo.toml"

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

CMD="${1:-check}"
if [ "$#" -gt 0 ]; then
  shift
fi

case "$CMD" in
  sync|check|stats|deferred-check)
    cd "$REPO_ROOT"
    if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
      if prebuilt_is_fresh "${HOME:-}/.local/bin/srx-docgen" "$REPO_ROOT/crates/srx-docgen"; then
        exec "$HOME/.local/bin/srx-docgen" "$CMD" "$@"
      elif prebuilt_is_fresh "${HOME:-}/.cargo/bin/srx-docgen" "$REPO_ROOT/crates/srx-docgen"; then
        exec "$HOME/.cargo/bin/srx-docgen" "$CMD" "$@"
      fi
    fi
    exec cargo run --quiet --manifest-path "$MANIFEST" -- "$CMD" "$@"
    ;;
  install-hooks)
    cd "$REPO_ROOT"
    git config core.hooksPath .githooks
    chmod +x "$REPO_ROOT/.githooks/pre-commit" "$REPO_ROOT/.githooks/pre-push" "$REPO_ROOT/.githooks/reference-transaction"
    echo "OK: Configured core.hooksPath=.githooks"
    ;;
  -h|--help|help)
    echo "Usage: scripts/docs.sh [sync|check|stats|deferred-check|install-hooks]"
    ;;
  *)
    echo "ERROR: Unknown subcommand: $CMD" >&2
    echo "Usage: scripts/docs.sh [sync|check|stats|deferred-check|install-hooks]" >&2
    exit 1
    ;;
esac
