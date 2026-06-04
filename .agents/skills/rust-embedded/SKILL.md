---
name: rust-embedded
description: 이 저장소에서 Rust 임베디드 프로젝트를 설계, 구현, 수정, 리뷰, 문서화할 때 사용한다. 특히 projects/rust-embedded 아래 no_std 펌웨어, Cargo crate, 호스트 테스트 가능한 게임 로직, 보드 HAL 어댑터, UF2 빌드, 펌웨어 플래시, Circuit Playground Express Rust 포팅, 펌웨어 복구 절차를 다룰 때 사용한다.
---

# Rust Embedded

## 기본 워크플로

1. 대상 보드, MCU, Rust target, 보드 설치 방식, 복구 절차를 먼저 확인한다.
2. 작업은 `develop`에서 `feature/...`, `fix/...`, `chore/...` 브랜치를 만들어 수행하고, 커밋 메시지는 브랜치 종류에 맞춘다.
3. 새 Rust 프로젝트는 기본적으로 `projects/rust-embedded/<project-name>/` 아래에 둔다.
4. 호스트 테스트 가능한 순수 로직과 보드 HAL 접근 코드를 분리한다.
5. 펌웨어 crate는 보드 메모리를 의식해 `no_std`, 작은 상태 머신, 명시적인 타이밍, allocation 없는 구조를 우선한다.
6. 펌웨어 플래시는 사용자가 연결 보드와 의도를 확인한 뒤에만 수행한다. UF2 복사, bootloader 진입, 시리얼 연결은 모두 실제 장치 작업으로 취급한다.
7. 보드 확인 전에는 호스트 테스트와 빌드 산출물 생성까지만 검증했다고 명확히 말한다.

## 프로젝트 경계

- 파일 생성/수정/삭제는 저장소 루트 내부의 프로젝트 파일로 제한한다.
- 이 저장소의 원격 GitHub PR/브랜치 작업, `/tmp` 계열 임시 경로 사용, 보드 설치 의도가 확인된 `/Volumes/CIRCUITPY` 쓰기는 프로젝트 작업으로 간주한다.
- 저장소 바깥 경로, 상위 디렉토리, 사용자 홈, 전역 설정, 다른 저장소나 `/Volumes/CIRCUITPY` 외 마운트 볼륨을 수정해야 하면 대상 경로와 이유를 먼저 보고하고 사용자 허가를 받은 뒤 진행한다. Rust UF2 플래시를 위한 `/Volumes/CPLAYBOOT` 쓰기도 이 허가 대상이다.

## 프로젝트 구조

저장소에 더 강한 관례가 없으면 새 Rust 펌웨어 프로젝트는 이 구조를 사용한다.

```text
projects/rust-embedded/<project-name>/
├── README.md
├── Cargo.toml
├── rust-toolchain.toml
├── memory.x
├── src/
│   ├── main.rs       # 보드 진입점
│   ├── game.rs       # 호스트 테스트 가능한 상태 전이
│   ├── input.rs      # 버튼/센서 입력 어댑터
│   ├── leds.rs       # NeoPixel/LED 출력 어댑터
│   └── sound.rs      # tone/PWM 출력 어댑터
└── tests/            # std 환경에서 검증 가능한 로직 테스트
```

보드 HAL과 PAC import는 `main.rs`나 얇은 어댑터 모듈에 가둔다. 게임 규칙, 점수, 타이머 계산, 입력 판정은 가능하면 `std` 없이도 테스트 가능한 순수 Rust로 유지한다.

## 개발 단계

- crate 버전이나 HAL 선택이 필요하면 공식 문서, crate README, 보드 예제를 확인하고 선택 근거를 README에 남긴다.
- CPX는 ATSAMD21G18, ARM Cortex-M0+ 보드로 다루고 Rust target은 `thumbv6m-none-eabi`를 기본 후보로 둔다.
- WAV 파일 재생은 1차 구현 범위에서 제외하고 짧은 tone이나 LED pulse로 대체한다.
- 긴 blocking delay보다 짧은 polling loop, monotonic timer, 상태 전이를 우선한다.
- panic 동작은 개발 단계에서 확인 가능한 방식으로 두고, 최종 펌웨어에서는 크기와 안정성을 우선한다.

## 테스트 단계

Cargo 프로젝트가 있으면 아래 순서로 검증한다.

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release
```

펌웨어 target 빌드가 분리되어 있으면 README에 적힌 target 명령을 따른다. 호스트 테스트는 게임 규칙과 상태 전이만 검증하며, NeoPixel 타이밍, 버튼 전기적 동작, PWM/tone 출력, bootloader 펌웨어 플래시는 실제 보드 테스트로 남긴다.

## 보드 설치 방식 판별

사용자가 "보드 설치", "보드 반영", "CPX에 올려줘", "장치에서 실행"처럼 장치 반영 의도를 말하면 먼저 대상 프로젝트를 판별한다.

- 대상이 `projects/rust-embedded/` 아래이면 Rust UF2 펌웨어 플래시로 처리한다.
- `.uf2`, `Cargo.toml`, `memory.x`, `rust-toolchain.toml`, `target/thumbv6m-none-eabi/` 산출물을 지정하면 Rust UF2 펌웨어 플래시로 처리한다.
- 프로젝트 이름이 `projects/micropython/`과 `projects/rust-embedded/` 양쪽에 있거나 대상이 불명확하면, 장치에 쓰기 전에 기술스택이나 경로를 확인한다.
- 기술스택이 판별되어도 연결된 보드와 실제 설치 의도를 확인하기 전에는 `CIRCUITPY`, `CPLAYBOOT`, 시리얼 장치에 접근하지 않는다.

## CPX Rust 펌웨어 플래시

Rust CPX 보드 설치는 `CIRCUITPY/code.py` 파일 복사가 아니라 보드 펌웨어를 UF2로 교체하는 작업이다.

1. 현재 보드가 CircuitPython 모드인지, bootloader `CPLAYBOOT` 모드인지 확인한다.
2. 기존 `CIRCUITPY` 내용 백업과 CircuitPython 복구 UF2 위치를 먼저 문서화한다.
3. `.uf2` 산출물이 생성됐는지 확인한다.
4. 사용자가 실제 펌웨어 플래시를 승인하면 `CPLAYBOOT`에 UF2를 복사한다.
5. 플래시 후 보드에서 최소 bring-up, LED, 버튼, 게임 루프, 복구 절차를 순서대로 확인한다.

Rust 펌웨어를 올리면 `CIRCUITPY/code.py`는 실행되지 않는다. Python 버전으로 돌아가려면 CircuitPython UF2를 다시 플래시해야 한다.
