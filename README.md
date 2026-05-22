# microcontroller-playground

마이크로컨트롤러 보드에서 게임과 기능을 여러 런타임으로 실험하는 Playground 성격의 monorepo다. 현재는 CircuitPython 프로젝트를 중심으로 관리하고, Rust `no_std` 펌웨어 실험을 추가하기 위한 구조를 함께 둔다.

## 구조

```text
projects/
├── micropython/      # MicroPython/CircuitPython 계열 프로젝트
└── rust-embedded/    # Rust bare-metal 펌웨어 프로젝트
```

## 규칙

이 저장소의 Codex 작업 규칙은 [AGENTS.md](./AGENTS.md)를 기준으로 한다. Claude Code 작업 규칙은 [CLAUDE.md](./CLAUDE.md)를 기준으로 한다.
프로젝트 로컬 Codex 실행 설정과 `--add-dir` 기반 보드 작업 방식은 [.codex/README.md](./.codex/README.md)를 기준으로 한다.

- 문서와 사용자-facing 설명은 기본적으로 한국어로 작성한다.
- 개발 작업은 `develop`에서 시작하고, `feature/...`, `fix/...`, `chore/...` 브랜치로 나눠 진행한다.
- 작업 후에는 GitHub PR을 통해 `develop`에 merge/sync 한다.
- 커밋 메시지는 브랜치 종류에 맞춰 `feat: `, `fix: `, `chore: ` 접두사를 사용한다.
- 릴리즈는 `develop`에서 `release/vX.Y.Z` 브랜치를 만들고 `main`으로 PR을 병합한 뒤 태그를 생성한다.
- 보드 설치/반영은 실제 장치에 코드를 올려 실행하는 작업이며, 프로젝트 경로에 따라 CircuitPython 파일 복사 또는 Rust UF2 펌웨어 플래시로 구분한다.
- 연결된 장치와 작업 의도를 확인하기 전에는 펌웨어 플래시, 마운트된 보드 파일 복사, 시리얼 연결을 수행하지 않는다.

## Codex 실행 추천 구조

이 저장소는 프로젝트 로컬 [.codex/config.toml](./.codex/config.toml)에 기본 approval과 sandbox 정책을 둔다. 신뢰된 프로젝트에서는 저장소 루트에서 `codex`를 실행하면 이 설정이 자동 적용되므로, 평소에는 전역 `~/.codex` 로그인 상태를 그대로 쓰는 다음 명령을 권장한다.

```bash
codex -- --full-auto
```

저장소 밖에서 이 프로젝트를 열 때는 작업 루트를 명시한다.

```bash
codex --cd /Users/houston/Documents/Personals/microcontroller-playground -- --full-auto
```

CircuitPython 보드 작업처럼 `/Volumes/CIRCUITPY` 쓰기가 필요할 때만 `--add-dir`를 명시한다.

```bash
codex --add-dir /Volumes/CIRCUITPY -- --full-auto
```

또는 보드 마운트 확인을 포함한 헬퍼 스크립트를 사용한다.

```bash
./.codex/run-with-circuitpy.sh -- --full-auto
```

`CODEX_HOME="$PWD/.codex"` 방식은 기본 사용법으로 권장하지 않는다. 인증과 캐시가 프로젝트 `.codex/` 아래로 분리되어 첫 실행 로그인과 별도 상태 관리가 생긴다. `--dangerously-bypass-approvals-and-sandbox`는 저장소 가드레일을 우회하므로 사용하지 않는다.

## 스킬

에이전트 작업 지침은 Codex용 `.agents/skills/`와 Claude Code용 `.claude/skills/` 아래에 둔다. 주요 스킬은 다음과 같다.

- `$micropython`: MicroPython/CircuitPython 프로젝트, Circuit Playground Express 예제, `code.py` 파일 복사, 센서/LED/사운드 같은 보드 상호작용 작업에 사용한다.
- `$rust-embedded`: Rust `no_std` 펌웨어, Cargo 프로젝트, CPX Rust 포팅, UF2 빌드/펌웨어 플래시/복구 절차에 사용한다.
- `$sync`: `raw/` 데이터에서 `wiki/` 문서를 생성 또는 갱신할 때 사용한다.
- `$log`: wiki 변경 이력을 `log.md`에 기록할 때 사용한다.
- `$release`: 버전 결정, release 브랜치, main PR, 태그, GitHub Release publish 절차에 사용한다.

## 문서

- [MicroPython 소개와 일반 Python 비교](./docs/python.md)
- [프로젝트 로컬 Codex 설정](./.codex/README.md)
- [Adafruit Circuit Playground 모델 비교](./docs/boards/circuit-playground.md)
- [Rust 개편 결정사항](./docs/rust/decisions.md)
- [저장소 Rust 확장 및 CPX 폭탄 해체 게임 포팅 계획](./docs/rust/port-plan.md)
- [Rust 포팅 및 저장소 개편 보고서](./report.md)

## 프로젝트

- [CircuitPython CPX 폭탄 해체 게임](./projects/micropython/cpx-bomb-defuse/README.md)
- [CircuitPython CPX Tilt Ground LED](./projects/micropython/cpx-tilt-ground-led/README.md)
- [Rust CPX 폭탄 해체 게임 포팅](./projects/rust-embedded/cpx-bomb-defuse/README.md)
