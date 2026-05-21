# Rust Toolchain

이 저장소의 CPX Rust 포팅은 Adafruit Circuit Playground Express용 `atsamd-rs` BSP를 기준으로 한다.

## 선택한 기준

- Board support crate: `circuit_playground_express = "0.12.1"`
- Panic handler: `panic-halt = "0.2"`
- Rust target: `thumbv6m-none-eabi`
- MCU: ATSAMD21G18A, Cortex-M0+
- Firmware memory map: CPX bootloader 8 KiB 영역을 비우고 `FLASH`를 `0x00000000 + 8K`에서 시작한다.

## 근거

- `atsamd-rs`는 SAMD21G 계열 BSP 목록에 Circuit Playground Express를 포함한다.
- `circuit_playground_express 0.12.1`은 `atsamd-hal 0.23.0`을 사용하고 `rt`, `samd21g`, `undoc-features`를 기본 feature로 둔다.
- `atsamd-rs` 예제는 SAMD21 계열 빌드 target으로 `thumbv6m-none-eabi`를 사용한다.
- CPX BSP의 `memory.x`는 기본 bootloader를 위해 flash 앞 8 KiB를 비운다.

## 로컬 준비

```bash
rustup target add thumbv6m-none-eabi
rustup component add rustfmt clippy
```

호스트 검증:

```bash
cd projects/rust-embedded/cpx-bomb-defuse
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

UF2 파일은 `target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2`에 생성된다. 실제 보드 복사는 연결된 CPX와 배포 의도를 확인한 뒤 진행한다.
