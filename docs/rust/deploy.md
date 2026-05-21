# Rust UF2 배포 절차

이 문서는 CPX Rust 펌웨어를 UF2로 만들고 `CPLAYBOOT`에 복사하는 절차를 설명한다.

## 전제

- 대상 보드는 Adafruit Circuit Playground Express다.
- Rust 펌웨어를 올리면 `CIRCUITPY/code.py`는 실행되지 않는다.
- 실제 보드로 복사하기 전에 현재 `CIRCUITPY` 내용을 백업하고 복구 절차를 확인한다.
- 연결된 보드와 배포 의도를 확인하지 않은 상태에서는 UF2를 복사하지 않는다.

## 빌드

```bash
cd projects/rust-embedded/cpx-bomb-defuse
rustup target add thumbv6m-none-eabi
rustup component add rustfmt clippy llvm-tools-preview
cargo test --lib
cargo fmt --check
cargo clippy --lib -- -D warnings
cargo build --release --features firmware --target thumbv6m-none-eabi --bin cpx-bomb-defuse
python3 scripts/elf_to_uf2.py \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2
```

산출물:

```text
projects/rust-embedded/cpx-bomb-defuse/target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2
```

## CPX를 CPLAYBOOT로 전환

1. CPX를 USB로 연결한다.
2. 보드의 reset 버튼을 빠르게 두 번 누른다.
3. macOS에서 `/Volumes/CPLAYBOOT`가 보이는지 확인한다.

```bash
ls /Volumes/CPLAYBOOT
```

## UF2 복사

아래 명령은 실제 펌웨어를 교체한다. 보드와 배포 의도를 확인한 뒤 실행한다.

```bash
cp projects/rust-embedded/cpx-bomb-defuse/target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2 /Volumes/CPLAYBOOT/
sync
```

복사가 끝나면 보드가 재부팅된다.

## 기대 동작

- 대기 상태에서 파란 NeoPixel 한 칸이 0.5초마다 이동한다.
- A 또는 B 버튼을 누르면 게임이 시작된다.
- 라운드 중 LED 색은 기대 입력을 뜻한다.
  - 파랑: A
  - 주황: B
  - 보라: A+B
- 성공하면 초록 pulse가 보이고, 실패하면 빨간 pulse가 보인다.
