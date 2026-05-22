#!/usr/bin/env bash
# 프로젝트 로컬 설정으로 Codex를 실행한다.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"

export CODEX_HOME="$SCRIPT_DIR"
exec codex --cd "$REPO_ROOT" "$@"
