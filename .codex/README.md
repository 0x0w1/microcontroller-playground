# 프로젝트 로컬 Codex 설정

이 디렉터리는 이 저장소에서 Codex CLI를 실행할 때 사용할 승인 정책과 샌드박스 경계를 고정한다. 전역 `~/.codex` 설정을 바꾸지 않고, 프로젝트 안에서만 같은 실행 방식을 공유하기 위한 설정이다.

## 기본 실행

프로젝트 루트에서 다음 명령을 사용한다.

```bash
./.codex/run.sh
```

이 스크립트는 `CODEX_HOME`을 `.codex/`로 지정하고, Codex의 작업 루트를 저장소 루트로 고정한다.

동일한 동작을 직접 실행하려면 다음처럼 실행한다.

```bash
CODEX_HOME="$PWD/.codex" codex --cd "$PWD"
```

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
./.codex/run-with-circuitpy.sh
```

이 스크립트는 다음 실행과 같다.

```bash
CODEX_HOME="$PWD/.codex" codex --cd "$PWD" --add-dir /Volumes/CIRCUITPY
```

보드 마운트 경로가 다르면 `CIRCUITPY_PATH`를 지정한다.

```bash
CIRCUITPY_PATH="/Volumes/MY_BOARD" ./.codex/run-with-circuitpy.sh
```

보드 작업 세션을 시작하기 전에는 연결된 장치, 대상 프로젝트, 수행할 작업을 먼저 확인한다. 이 저장소에서는 확인 없이 마운트된 보드로 파일을 복사하거나 시리얼 연결을 열지 않는다.

## 최초 실행

`CODEX_HOME`은 인증 파일, 로그, 캐시도 저장한다. 첫 실행 때 로그인이 필요할 수 있으며, 이 파일들은 `.codex/.gitignore`로 제외되어 로컬에만 남는다.
