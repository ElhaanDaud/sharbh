#!/usr/bin/env bash
set -euo pipefail

# Sharbh design dossier front-door command (Bash 3.2+ compatible).
# Delegates to standalone zero-dependency crates/srx-dossier and orchestrates
# docs.sh + track.sh sync during `sync`.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
MANIFEST="$REPO_ROOT/crates/srx-dossier/Cargo.toml"

run_dossier() {
  if [ -x "${HOME:-}/.local/bin/srx-dossier" ]; then
    "$HOME/.local/bin/srx-dossier" "$@"
  elif [ -x "${HOME:-}/.cargo/bin/srx-dossier" ]; then
    "$HOME/.cargo/bin/srx-dossier" "$@"
  else
    (cd "$REPO_ROOT" && cargo run --quiet --manifest-path "$MANIFEST" -- "$@")
  fi
}

CMD="${1:-audit}"
if [ "$#" -gt 0 ]; then
  shift
fi

case "$CMD" in
  sync)
    cd "$REPO_ROOT"
    run_dossier refresh --write "$@"
    "$REPO_ROOT/scripts/docs.sh" sync
    "$REPO_ROOT/scripts/track.sh" scan
    "$REPO_ROOT/scripts/track.sh" render
    "$REPO_ROOT/scripts/docs.sh" check
    "$REPO_ROOT/scripts/track.sh" check
    run_dossier check
    echo "---"
    run_dossier audit
    echo "--- Top 10 queued dossiers ---"
    run_dossier queue --limit 10
    ;;
  audit|queue|refresh|discover|scaffold|check)
    cd "$REPO_ROOT"
    run_dossier "$CMD" "$@"
    ;;
  -h|--help|help)
    echo "Usage: scripts/design.sh [sync|audit|queue|refresh|discover|scaffold|check] [options]"
    echo ""
    echo "Front-door workflow:"
    echo "  scripts/design.sh sync [--offline] [--tier <tier>] [--slug <slug>]"
    echo "      Refresh verified metadata, sync docs/tracker, run checks, and show top queue."
    echo ""
    run_dossier --help
    ;;
  *)
    echo "ERROR: Unknown subcommand: $CMD" >&2
    echo "Usage: scripts/design.sh [sync|audit|queue|refresh|discover|scaffold|check]" >&2
    exit 1
    ;;
esac
