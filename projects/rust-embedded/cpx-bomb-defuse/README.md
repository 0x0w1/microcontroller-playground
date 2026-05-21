# Rust CPX 폭탄 해체 게임

`projects/micropython/cpx-bomb-defuse/`의 CircuitPython 게임을 Adafruit Circuit Playground Express용 Rust `no_std` 펌웨어로 포팅하는 프로젝트다.

## 대상

- 보드: Adafruit Circuit Playground Express
- MCU: ATSAMD21G18, ARM Cortex-M0+
- Rust target: `thumbv6m-none-eabi`
- 배포 방식: UF2 bootloader를 통한 `.uf2` 복사
- Board support crate: `circuit_playground_express = "0.12.1"`

## 1차 구현 범위

- 대기 화면: 파란 LED 1개가 0.5초마다 이동
- 게임 시작: A 또는 B 버튼
- 입력 판정: 파랑 A, 주황 B, 보라 A+B
- 카운트다운과 레벨 계산
- 성공/실패 LED 피드백
- WAV 대신 짧은 tone 또는 LED pulse

## 제외 범위

- WAV 파일 재생
- 가속도 센서 보너스 입력
- 터치 패드 확장
- 인터럽트 기반 입력 샘플링

## 현재 구조

```text
projects/rust-embedded/cpx-bomb-defuse/
├── Cargo.toml
├── rust-toolchain.toml
├── memory.x
├── src/
│   ├── main.rs
│   ├── game.rs
│   ├── input.rs
│   ├── leds.rs
│   └── sound.rs
└── tests/
```

현재 `src/main.rs`는 CPX NeoPixel 링과 A/B 버튼으로 폭탄 해체 게임의 1차 상태 루프를 실행한다. 대기 상태에서는 파란 LED 한 칸이 이동하고, 라운드 중에는 기대 입력 색상으로 남은 카운트다운 LED를 표시한다. WAV/tone은 아직 사용하지 않고 tick, 성공, 실패 피드백은 LED pulse로 표시한다.

## 호스트 검증

```bash
cargo test --lib
cargo fmt --check
cargo clippy --lib -- -D warnings
cargo check --lib --target thumbv6m-none-eabi
cargo build --release --features firmware --target thumbv6m-none-eabi --bin cpx-bomb-defuse
rustup component add llvm-tools-preview
python3 scripts/elf_to_uf2.py \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2
```

## 검증 기준

호스트에서는 게임 규칙, 입력 액션 판정, 카운트다운 시간 계산, 점수 상태 전이를 테스트한다. 보드에서는 UF2 플래시, 대기 LED 애니메이션, A/B/A+B 입력, 레벨 상승, 실패 후 리셋, CircuitPython 복구를 따로 확인한다.
