#!/usr/bin/env bash
set -euo pipefail

# Sharbh documentation sync and validation wrapper (Bash 3.2+ compatible).
# Delegates to the standalone zero-dependency crates/srx-docgen package.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
MANIFEST="$REPO_ROOT/crates/srx-docgen/Cargo.toml"

CMD="${1:-check}"
if [ "$#" -gt 0 ]; then
  shift
fi

case "$CMD" in
  sync|check|stats|deferred-check)
    cd "$REPO_ROOT"
    if [ "${SRX_NO_PREBUILT:-0}" != "1" ]; then
      if [ -x "${HOME:-}/.local/bin/srx-docgen" ]; then
        exec "$HOME/.local/bin/srx-docgen" "$CMD" "$@"
      elif [ -x "${HOME:-}/.cargo/bin/srx-docgen" ]; then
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
