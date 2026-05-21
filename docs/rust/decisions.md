# Rust 개편 결정사항

이 문서는 `docs/rust/port-plan.md`를 실행 가능한 저장소 규칙으로 좁힌 결정 기록이다.

## 확정한 결정

- 저장소 범위는 MicroPython/CircuitPython 전용에서 여러 마이크로컨트롤러 런타임 실험으로 확장한다.
- 프로젝트 경계는 런타임 기준으로 나눈다. Python 계열은 `projects/micropython/`, Rust 펌웨어는 `projects/rust-embedded/`를 사용한다.
- 기존 CircuitPython 프로젝트는 `projects/micropython/` 아래로 이동한다.
- Rust의 첫 대상은 CPX 폭탄 해체 게임이다. 위치는 `projects/rust-embedded/cpx-bomb-defuse/`다.
- 이번 개편에서는 Rust 프로젝트 골격까지 만들고, 최종 목표는 Rust 1차 게임 기능 구현까지 진행한다.
- Rust 1차 구현은 WAV 재생을 제외하고 tone 또는 LED pulse 기반 피드백으로 시작한다.
- CPX Rust 배포는 CircuitPython 파일 복사가 아니라 UF2 펌웨어 교체로 다룬다.
- GitHub repository 이름은 `microcontroller-playground`로 변경했다.
- 전체 작업은 phase로 나누고, 각 phase 완료 시 minor 버전으로 릴리즈한다.
- 마지막 phase에서 최상위 `report.md`를 추가하고 최종 릴리즈한다.

## 보류한 결정

- `atsamd-rs`, `circuit_playground_express` crate, UF2 변환 도구의 구체 버전은 Rust 구현 작업 때 공식 문서와 예제를 확인한 뒤 고정한다.
- 공통 HAL 래퍼나 workspace crate는 Rust 프로젝트가 둘 이상 생긴 뒤 필요성이 확인되면 추가한다.

## 완료 기준

- 최상위 README가 런타임 중립 구조를 설명한다.
- 기존 CircuitPython 프로젝트의 경로와 배포 명령이 새 위치를 가리킨다.
- Rust 작업을 위한 repo-local skill인 `$rust-embedded`가 추가된다.
- Rust 포팅 프로젝트 골격이 생긴다.
- Phase별 PR과 minor release 흐름이 문서화된다.
