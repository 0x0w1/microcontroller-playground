# Rust 펌웨어

이 디렉터리는 저장소의 Rust `no_std` 펌웨어 실험과 운영 규칙을 담는다.

- [개편 결정사항](./decisions.md)
- [Rust toolchain](./toolchain.md)
- [Rust UF2 배포 절차](./deploy.md)
- [CircuitPython 복구 절차](./recovery.md)
- [Rust 포팅 검증 체크리스트](./checklist.md)
- [CPX 폭탄 해체 게임 Rust 포팅 계획](./port-plan.md)

Rust 프로젝트는 `projects/rust-embedded/` 아래에 둔다. 실제 보드 배포는 UF2 펌웨어를 `CPLAYBOOT`에 복사하는 방식이며, CircuitPython 프로젝트처럼 `CIRCUITPY/code.py`를 교체하는 방식이 아니다.
