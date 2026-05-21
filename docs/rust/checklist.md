# Rust 포팅 검증 체크리스트

이 체크리스트는 `projects/rust-embedded/cpx-bomb-defuse`의 Rust 펌웨어와 `projects/micropython/cpx-bomb-defuse`의 CircuitPython 구현 차이를 확인하기 위한 기준이다.

## 호스트 검증

저장소 루트 기준:

```bash
cd projects/rust-embedded/cpx-bomb-defuse
cargo test --lib
cargo fmt --check
cargo clippy --lib -- -D warnings
cargo check --lib --target thumbv6m-none-eabi
cargo build --release --features firmware --target thumbv6m-none-eabi --bin cpx-bomb-defuse
python3 scripts/elf_to_uf2.py \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse \
  target/thumbv6m-none-eabi/release/cpx-bomb-defuse.uf2
```

## 보드 검증

실제 보드 작업은 연결된 CPX와 배포 의도를 확인한 뒤 진행한다.

- `CPLAYBOOT` 드라이브가 보인다.
- UF2 복사가 끝난 뒤 보드가 재부팅된다.
- 대기 상태에서 파란 NeoPixel 한 칸이 0.5초마다 이동한다.
- A 또는 B 버튼으로 게임이 시작된다.
- 시작 버튼을 떼기 전에는 첫 라운드 입력으로 판정하지 않는다.
- 파란 LED 라운드는 A 버튼으로 성공한다.
- 주황 LED 라운드는 B 버튼으로 성공한다.
- 보라 LED 라운드는 A+B 동시 입력으로 성공한다.
- 틀린 입력은 실패 상태로 전환된다.
- 제한 시간이 지나면 실패 상태로 전환된다.
- 성공 피드백은 초록 LED pulse로 보인다.
- 실패 피드백은 빨간 LED pulse로 보인다.
- 실패 후 점수와 레벨이 초기화된다.

## Python/Rust 기능 차이

| 항목 | CircuitPython | Rust 1차 포팅 |
| --- | --- | --- |
| 배포 방식 | `CIRCUITPY/code.py`와 모듈 파일 복사 | `CPLAYBOOT`에 UF2 복사 |
| 런타임 | CircuitPython interpreter | Rust `no_std` bare-metal firmware |
| 게임 입력 | A, B, A+B | A, B, A+B |
| 난이도 | 5점마다 레벨 상승 | 5점마다 레벨 상승 |
| 카운트다운 | NeoPixel 개수 감소 | NeoPixel 개수 감소 |
| tick 피드백 | WAV 또는 tone fallback | LED pulse |
| 성공 피드백 | tone + 초록 LED | 초록 LED pulse |
| 실패 피드백 | WAV 또는 tone + 빨간 LED | 빨간 LED pulse |
| WAV 파일 | `tick*.wav`, `boom.wav` 선택 사용 | 미지원 |
| 복구 | 파일 재복사 | CircuitPython UF2 재플래시 후 파일 복사 |

## 알려진 제한

- Rust 1차 포팅은 실제 보드 플래시 검증 전까지 빌드/UF2 생성 검증 상태로 본다.
- Rust 1차 포팅은 WAV 재생을 지원하지 않는다.
- Rust 1차 포팅은 난수 입력 대신 점수 기반 순환 입력을 사용한다.
- 터치 패드, 가속도 센서, 슬라이드 스위치 난이도 모드는 아직 구현하지 않았다.
