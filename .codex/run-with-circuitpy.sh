#!/usr/bin/env bash
# CircuitPython 마운트를 명시적으로 writable root에 추가해 Codex를 실행한다.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
CIRCUITPY_PATH="${CIRCUITPY_PATH:-/Volumes/CIRCUITPY}"

if [[ ! -d "$CIRCUITPY_PATH" ]]; then
  printf 'CircuitPython 마운트를 찾을 수 없습니다: %s\n' "$CIRCUITPY_PATH" >&2
  printf '보드를 연결하거나 CIRCUITPY_PATH를 마운트 경로로 지정하세요.\n' >&2
  exit 1
fi

cat >&2 <<'NOTICE'
이 세션은 CircuitPython 마운트를 writable directory로 추가합니다.
연결된 보드와 수행할 보드 작업을 확인한 뒤에만 사용하세요.
NOTICE

exec codex --cd "$REPO_ROOT" --add-dir "$CIRCUITPY_PATH" "$@"
