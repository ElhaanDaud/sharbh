#!/usr/bin/env bash
set -euo pipefail

# Sharbh master release packager (Bash 3.2+ compatible).
# Reads root VERSION and dispatches to single-word target scripts.

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
VERSION_FILE="$REPO_ROOT/VERSION"

if [ ! -f "$VERSION_FILE" ]; then
  echo "ERROR: Missing VERSION file at $VERSION_FILE" >&2
  exit 1
fi
VERSION="$(tr -d ' \t\r\n' < "$VERSION_FILE")"

TARGET="all"
OUT_DIR="$REPO_ROOT/dist/v$VERSION"
DRY_RUN=0

usage() {
  cat <<EOF
Usage: package.sh [--target all|cli|macos|linux|windows|web|mobile|tablet|tv|relay] [--out <dir>] [--dry-run]
EOF
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --target)
      TARGET="${2:-}"
      shift 2
      ;;
    --out)
      OUT_DIR="${2:-}"
      shift 2
      ;;
    --dry-run)
      DRY_RUN=1
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: Unknown argument: $1" >&2
      usage >&2
      exit 1
      ;;
  esac
done

PASS_ARGS="--out $OUT_DIR"
if [ "$DRY_RUN" -eq 1 ]; then
  PASS_ARGS="$PASS_ARGS --dry-run"
fi

echo "==> Sharbh Packager v$VERSION (target=$TARGET, dry_run=$DRY_RUN, out=$OUT_DIR)"

run_target() {
  name="$1"
  script="$SCRIPT_DIR/$name.sh"
  if [ ! -x "$script" ]; then
    echo "ERROR: Target script not executable: $script" >&2
    exit 1
  fi
  if [ "$DRY_RUN" -eq 1 ]; then
    "$script" --out "$OUT_DIR" --dry-run
  else
    "$script" --out "$OUT_DIR"
  fi
}

case "$TARGET" in
  all)
    run_target cli
    run_target macos
    run_target linux
    run_target windows
    run_target web
    run_target mobile
    run_target tv
    run_target relay
    ;;
  tablet)
    echo "NOTE: 'tablet' is merged into Universal 'mobile' packaging."
    run_target mobile
    ;;
  cli|macos|linux|windows|web|mobile|tv|relay)
    run_target "$TARGET"
    ;;
  *)
    echo "ERROR: Invalid target: $TARGET" >&2
    usage >&2
    exit 1
    ;;
esac

if [ "$DRY_RUN" -eq 1 ]; then
  echo "[dry-run] Would write SHA256SUMS inside $OUT_DIR"
  if [ -n "${SHARBH_SIGNING_KEY:-}" ]; then
    echo "[dry-run] Would sign SHA256SUMS with ssh-keygen -Y sign -f $SHARBH_SIGNING_KEY -n file"
  fi
  echo "==> Dry-run complete for Sharbh v$VERSION"
  exit 0
fi

mkdir -p "$OUT_DIR"
(
  cd "$OUT_DIR"
  : > SHA256SUMS
  if command -v sha256sum >/dev/null 2>&1; then
    for f in *; do
      [ -f "$f" ] || continue
      case "$f" in SHA256SUMS|SHA256SUMS.sig) continue ;; esac
      sha256sum -- "$f" >> SHA256SUMS
    done
  elif command -v shasum >/dev/null 2>&1; then
    for f in *; do
      [ -f "$f" ] || continue
      case "$f" in SHA256SUMS|SHA256SUMS.sig) continue ;; esac
      shasum -a 256 -- "$f" >> SHA256SUMS
    done
  else
    echo "ERROR: Neither sha256sum nor shasum found." >&2
    exit 1
  fi
)

if [ -n "${SHARBH_SIGNING_KEY:-}" ]; then
  ssh-keygen -Y sign -f "$SHARBH_SIGNING_KEY" -n file "$OUT_DIR/SHA256SUMS"
  echo "==> Signed $OUT_DIR/SHA256SUMS.sig"
fi

echo "==> Packaging complete: $OUT_DIR"
