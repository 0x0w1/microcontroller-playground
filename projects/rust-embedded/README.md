# Rust 프로젝트

Rust bare-metal 펌웨어 프로젝트를 둔다. 새 프로젝트는 기본적으로 `projects/rust-embedded/<project-name>/` 구조를 사용한다.

## 현재 프로젝트

- [cpx-bomb-defuse](./cpx-bomb-defuse/README.md): CircuitPython 폭탄 해체 게임의 Rust 포팅

## 공통 원칙

- `no_std` 펌웨어와 호스트 테스트 가능한 순수 로직을 분리한다.
- 보드 HAL 접근은 얇은 어댑터에 가둔다.
- 보드 배포는 UF2 산출물 생성, 기존 보드 백업, CircuitPython 복구 절차 확인 뒤 수행한다.
- 실제 장치로 UF2를 복사하거나 시리얼 콘솔을 열기 전에 연결된 장치와 작업 의도를 확인한다.
