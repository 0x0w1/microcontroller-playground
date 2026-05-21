# Rust 포팅 및 저장소 개편 보고서

## 요약

`micropython-playground`는 `microcontroller-playground`로 이름을 바꾸고, MicroPython/CircuitPython 중심 저장소에서 여러 마이크로컨트롤러 런타임을 실험하는 구조로 확장했다. 기존 CircuitPython 프로젝트는 MicroPython 계열 영역으로 정리했고, Rust `no_std` 펌웨어 프로젝트와 전용 작업 skill, 배포/복구 문서를 추가했다.

첫 Rust 대상은 CPX 폭탄 해체 게임이다. Rust 포팅은 CircuitPython 파일을 `CIRCUITPY`에 복사하는 방식이 아니라, `thumbv6m-none-eabi` firmware를 빌드해 UF2로 변환한 뒤 `CPLAYBOOT`에 복사하는 방식으로 정리했다.

## Phase 결과

| Phase | Release | 결과 |
| --- | --- | --- |
| Phase 1 | `v0.5.0` | 런타임별 프로젝트 구조, Rust 프로젝트 골격, repo-local Rust skill, repository rename |
| Phase 2 | `v0.6.0` | Rust toolchain, CPX BSP 설정, 최소 firmware bring-up, NeoPixel idle animation, UF2 생성 |
| Phase 3 | `v0.7.0` | Rust 게임 규칙, 버튼 입력, 카운트다운 LED, 성공/실패 LED pulse 피드백 |
| Phase 4 | `v0.8.0` | UF2 배포 문서, CircuitPython 복구 문서, 보드 검증 체크리스트 |
| Phase 5 | `v0.9.0` | 최종 보고서와 문서 검수 |

## 현재 구조

```text
projects/
├── micropython/
│   ├── cpx-bomb-defuse/
│   └── cpx-tilt-ground-led/
└── rust-embedded/
    └── cpx-bomb-defuse/
```

문서는 `docs/` 아래로 정리했다.

```text
docs/
├── boards/
├── rust/
└── python.md
```

## Rust 구현 상태

- Board support crate: `circuit_playground_express = "0.12.1"`
- Rust target: `thumbv6m-none-eabi`
- 배포 산출물: `cpx-bomb-defuse.uf2`
- 구현된 입력: A, B, A+B
- 구현된 출력: NeoPixel 대기 애니메이션, 카운트다운, 성공/실패 LED pulse
- 구현된 테스트: 게임 규칙, 입력 판정, 레벨/카운트다운 계산, pulse helper

## 검증한 명령

Rust 프로젝트:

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

MicroPython/CircuitPython 프로젝트:

```bash
cd projects/micropython/cpx-bomb-defuse
uv run pytest
uv run ruff check .

cd ../cpx-tilt-ground-led
uv run pytest
uv run ruff check .
```

## 남은 제약

- 실제 CPX에 Rust UF2를 복사하는 작업은 펌웨어 교체이므로, 연결된 보드와 배포 의도 확인 없이는 수행하지 않았다.
- Rust 1차 포팅은 WAV 재생을 지원하지 않고 LED pulse로 피드백한다.
- Rust 1차 포팅은 난수 입력 대신 점수 기반 순환 입력을 사용한다.
- 터치 패드, 가속도 센서, 슬라이드 스위치 난이도 모드는 아직 구현하지 않았다.
- 실제 보드 검증은 `docs/rust/checklist.md`를 기준으로 별도 수행해야 한다.

## 주요 문서

- [Phase 로드맵](./docs/roadmap.md)
- [Rust toolchain](./docs/rust/toolchain.md)
- [Rust UF2 배포 절차](./docs/rust/deploy.md)
- [CircuitPython 복구 절차](./docs/rust/recovery.md)
- [Rust 포팅 검증 체크리스트](./docs/rust/checklist.md)
