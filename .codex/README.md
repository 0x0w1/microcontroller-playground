# 프로젝트 로컬 Codex 설정

이 디렉터리는 이 저장소에서 Codex CLI를 실행할 때 사용할 승인 정책과 샌드박스 경계를 고정한다. 신뢰된 프로젝트에서는 저장소 루트에서 `codex`를 실행할 때 프로젝트 로컬 `.codex/config.toml`이 적용된다.

## 기본 실행

프로젝트 루트에서 다음 명령을 사용한다.

```bash
codex -- --full-auto
```

저장소 밖에서 이 프로젝트를 열 때는 작업 루트를 명시한다.

```bash
codex --cd /Users/houston/Documents/Personals/microcontroller-playground -- --full-auto
```

일상 실행에서는 `CODEX_HOME`을 프로젝트 `.codex/`로 바꾸지 않는다. `CODEX_HOME`을 분리하면 전역 로그인, 캐시, 세션을 재사용하지 못해 첫 실행 로그인과 별도 상태 관리가 생긴다.

## 기본 정책

- `workspace-write` 샌드박스를 사용한다.
- 저장소 workspace에는 쓰기 가능하다.
- `/tmp`와 운영체제 임시 디렉터리는 사용할 수 있다.
- `/Volumes/CIRCUITPY`는 기본 writable root에 포함하지 않는다.
- workspace와 임시 디렉터리 밖의 durable write는 명시적 승인이 필요하다.
- 네트워크 접근은 기본 차단한다.
- approval prompt는 `auto_review`가 아니라 사용자가 직접 검토한다.

`workspace-write`는 쓰기 경계를 중심으로 하는 샌드박스다. workspace 밖 로컬 파일의 읽기까지 강하게 격리해야 하는 작업에는 별도 permission profile을 검토한다.

## CircuitPython 보드 작업

CircuitPython 보드에 파일을 복사하거나 `/Volumes/CIRCUITPY`를 직접 다룰 때만 `--add-dir`로 보드 마운트를 명시한다.

```bash
codex --add-dir /Volumes/CIRCUITPY -- --full-auto
```

스크립트를 사용해도 된다.

```bash
./.codex/run-with-circuitpy.sh -- --full-auto
```

보드 마운트 경로가 다르면 `CIRCUITPY_PATH`를 지정한다.

```bash
CIRCUITPY_PATH="/Volumes/MY_BOARD" ./.codex/run-with-circuitpy.sh
```

보드 작업 세션을 시작하기 전에는 연결된 장치, 대상 프로젝트, 수행할 작업을 먼저 확인한다. 이 저장소에서는 확인 없이 마운트된 보드로 파일을 복사하거나 시리얼 연결을 열지 않는다.

## 피해야 할 실행

`--dangerously-bypass-approvals-and-sandbox`는 이 저장소의 approval과 sandbox 가드레일을 우회하므로 사용하지 않는다.

`CODEX_HOME="$PWD/.codex" codex` 형태도 기본 사용법으로 권장하지 않는다. 프로젝트 정책 파일은 유지하되 인증과 로컬 상태는 전역 `~/.codex`를 사용하는 편이 일상 작업에 적합하다.
