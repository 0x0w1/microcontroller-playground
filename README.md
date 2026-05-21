# microcontroller-playground

마이크로컨트롤러 보드에서 게임과 기능을 여러 런타임으로 실험하는 Playground 성격의 monorepo다. 현재는 CircuitPython 프로젝트를 중심으로 관리하고, Rust `no_std` 펌웨어 실험을 추가하기 위한 구조를 함께 둔다.

## 구조

```text
projects/
├── micropython/      # MicroPython/CircuitPython 계열 프로젝트
└── rust-embedded/    # Rust bare-metal 펌웨어 프로젝트
```

## 문서

- [MicroPython 소개와 일반 Python 비교](./docs/python.md)
- [Adafruit Circuit Playground 모델 비교](./docs/boards/circuit-playground.md)
- [Rust 개편 결정사항](./docs/rust/decisions.md)
- [저장소 Rust 확장 및 CPX 폭탄 해체 게임 포팅 계획](./docs/rust/port-plan.md)

## 프로젝트

- [CircuitPython CPX 폭탄 해체 게임](./projects/micropython/cpx-bomb-defuse/README.md)
- [CircuitPython CPX Tilt Ground LED](./projects/micropython/cpx-tilt-ground-led/README.md)
- [Rust CPX 폭탄 해체 게임 포팅](./projects/rust-embedded/cpx-bomb-defuse/README.md)
