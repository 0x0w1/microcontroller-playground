#!/usr/bin/env bash
# CircuitPython 마운트를 명시적으로 writable root에 추가해 Codex를 실행한다.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
CIRCUITPY_PATH="${CIRCUITPY_PATH:-/Volumes/CIRCUITPY}"

if [[ ! -d "$CIRCUITPY_PATH" ]]; then
  printf 'CircuitPython mount not found: %s\n' "$CIRCUITPY_PATH" >&2
  printf 'Connect the board or set CIRCUITPY_PATH to the mounted volume path.\n' >&2
  exit 1
fi

cat >&2 <<'NOTICE'
This session adds the CircuitPython mount as a writable directory.
Use it only after confirming the connected board and intended board action.
NOTICE

export CODEX_HOME="$SCRIPT_DIR"
exec codex --cd "$REPO_ROOT" --add-dir "$CIRCUITPY_PATH" "$@"
