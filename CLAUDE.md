# 저장소 규칙

이 파일은 Claude Code가 이 저장소에서 작업할 때 따라야 하는 규칙을 정의한다. OpenAI Codex용 동일 규칙은 `AGENTS.md`에 있다.

## 언어와 문서

- 사용자가 다르게 요청하지 않으면 저장소 문서와 사용자-facing 설명은 한국어로 작성한다.
- 계획, 가이드, 보드 설치 메모, 사용법 같은 문서 산출물은 사용자가 다른 형식을 명시하지 않는 한 반드시 `.md` 파일로 만든다.

## Git 워크플로

- 개발 작업은 `develop` 브랜치를 기준으로 시작한다. 작업 종류에 따라 `feature/...`, `fix/...`, `chore/...` 브랜치를 만들고, 작업 후 GitHub PR을 통해 `develop`에 merge/sync 한다.
- 작업 브랜치 커밋 메시지는 브랜치 종류에 맞춰 자동 작성한다. `feature/...`는 `feat: `, `fix/...`는 `fix: `, `chore/...`는 `chore: `로 시작해야 한다.
- 릴리즈는 `develop`에서 `release/vX.Y.Z` 브랜치를 만들고, 이 브랜치에서 `main`으로 PR을 생성해 conflict가 없으면 merge 한 뒤 `main`에 태그를 생성한다. 사용자가 릴리즈 버전이나 `major`/`minor`/`patch`를 지정하지 않으면 `patch` 릴리즈로 해석한다.

## 스킬 선택

이 저장소는 `.claude/skills/` 아래에 작업 유형별 스킬을 정의한다. Claude는 사용자 요청이 해당 스킬의 description에 해당하면 Skill 도구로 명시적으로 호출하거나 해당 스킬 파일을 읽고 따른다.

- MicroPython, CircuitPython, Circuit Playground Express, 임베디드 게임, 장난감, 센서 로깅, IoT 실험, 하드웨어 예제 작업은 `micropython` 스킬을 사용한다.
- Rust `no_std` 펌웨어, Cargo 프로젝트, 임베디드 Rust 테스트, UF2 빌드/펌웨어 플래시/복구 절차는 `rust-embedded` 스킬을 사용한다.
- `develop` -> `main` 릴리즈, `release/vX.Y.Z` 브랜치 생성, 태그 push, GitHub Release publish는 `release` 스킬을 사용한다.
- 변경된 wiki 파일을 `log.md`에 기록하고 PR로 반영하는 작업은 `log` 스킬을 사용한다.
- `raw/` 데이터를 `wiki/` 문서로 동기화하는 작업은 `sync` 스킬을 사용한다.

## 보드 작업 공통 규칙

- "릴리즈"는 GitHub `main` 병합, 버전 태그 생성, GitHub Release publish를 뜻한다.
- "보드 설치" 또는 "보드 반영"은 CPX 같은 실제 장치에 코드를 올려 실행하는 작업을 뜻한다. 대상이 `projects/micropython/`이면 CircuitPython 파일 복사로, `projects/rust-embedded/`이면 Rust UF2 펌웨어 플래시로 처리한다.
- 같은 프로젝트명이 양쪽 런타임에 있거나 대상 경로/파일이 불명확하면 장치에 쓰기 전에 기술스택 또는 경로를 확인한다.
- Circuit Playground Express는 CircuitPython 우선으로 다룬다. 입문자 친화적인 Express 프로젝트에서는 `code.py`와 `adafruit_circuitplayground` API를 우선한다.
- Circuit Playground Express에 BLE나 Wi-Fi가 있다고 가정하지 않는다. BLE가 필요하면 Circuit Playground Bluefruit를, Wi-Fi가 필요하면 네트워크 지원 보드를 권장한다.
- 보드 코드는 작고 메모리를 의식해서 작성한다. CPython 전용 패키지, 큰 의존성, OS별 가정, 긴 blocking 루프, 무제한으로 증가하는 데이터를 피한다.
- 가능한 경우 호스트에서 테스트할 수 있는 순수 로직과 하드웨어 접근 코드를 분리한다.
- 호스트 테스트와 개발 도구 실행은 `uv`를 우선 사용한다. 예: `uv sync --dev`, `uv run pytest`, `uv run ruff check .`
- `uv` 테스트 대상은 계산, 상태 전이, 입력 해석, 출력 결정 같은 순수 로직으로 제한하고, `machine`, `board`, `digitalio`, `adafruit_circuitplayground` 같은 하드웨어 API는 얇은 어댑터로 분리해 실제 보드에서 확인한다.
- Rust 프로젝트는 호스트에서 테스트 가능한 순수 로직과 보드 HAL 접근 코드를 분리한다. 펌웨어 플래시는 UF2 파일을 만들고 사용자가 연결 보드와 설치 의도를 확인한 뒤에만 수행한다.

## 안전 규칙

- 연결된 장치와 원하는 작업을 확인하지 않은 상태에서는 펌웨어 플래시, 마운트된 보드로 파일 복사, 시리얼 연결을 수행하지 않는다.
- 보드 확인 전에는 호스트 테스트와 빌드 산출물 생성까지만 검증했다고 명확히 말한다.
- 커밋 전에는 `git status`로 의도하지 않은 파일이 섞이지 않았는지 확인한다. 특히 `.env`, `secrets.json` 같은 민감 파일이 스테이징되지 않도록 한다.
