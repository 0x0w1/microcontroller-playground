# Phase 로드맵

이 저장소 개편은 phase 단위로 진행한다. 각 phase는 여러 PR을 `develop`에 머지한 뒤 minor 버전으로 릴리즈한다.

## Phase 1: 저장소 개편 기반

목표 버전: `v0.5.0`

- PR 1: `projects/micropython`, `projects/rust-embedded`, `docs/` 구조 개편
- PR 2: 저장소 전용 `$rust-embedded` skill 추가
- PR 3: GitHub repository 이름을 `microcontroller-playground`로 변경하고 문서 이름 정리

완료 기준:

- 기존 CircuitPython 프로젝트가 `projects/micropython/` 아래에서 테스트된다.
- Rust 프로젝트 시작점이 `projects/rust-embedded/` 아래에 생긴다.
- Rust 작업 시 사용할 skill과 운영 규칙이 문서화된다.
- GitHub repository와 최상위 README가 `microcontroller-playground` 이름을 사용한다.

## Phase 2: Rust toolchain과 CPX bring-up

목표 버전: `v0.6.0`

- PR 1: Rust toolchain, target, UF2 빌드 문서와 최소 crate 골격
- PR 2: CPX 최소 펌웨어 bring-up
- PR 3: NeoPixel 대기 애니메이션

완료 기준:

- 호스트에서 Rust 테스트와 포맷/린트 검증을 실행할 수 있다.
- CPX용 UF2 산출물을 만들 수 있다.
- 보드에서 최소 LED 또는 NeoPixel 출력이 확인된다.

## Phase 3: Rust 폭탄 해체 게임 1차 구현

목표 버전: `v0.7.0`

- PR 1: 호스트 테스트 가능한 게임 상태, 레벨, 카운트다운 로직
- PR 2: A/B/A+B 입력 처리
- PR 3: LED 카운트다운과 성공/실패 피드백
- PR 4: tone 또는 LED pulse 기반 사운드 피드백

완료 기준:

- Rust 구현이 CircuitPython 버전의 1차 게임 규칙을 따른다.
- WAV 재생 없이도 게임 시작, 성공, 실패, 레벨 상승이 동작한다.
- 호스트 테스트가 핵심 상태 전이를 검증한다.

## Phase 4: 배포, 복구, 검증 정리

목표 버전: `v0.8.0`

- PR 1: UF2 배포 절차 문서화
- PR 2: CircuitPython 복구 절차 문서화
- PR 3: Python/Rust 기능 차이와 보드 테스트 체크리스트 정리

완료 기준:

- Rust 펌웨어 배포 전 백업, 배포, 복구 절차가 한 문서에서 따라갈 수 있다.
- Python 버전으로 되돌리는 절차가 명확하다.
- 보드 테스트 체크리스트가 phase별 구현 범위를 검증한다.

## Phase 5: 최종 보고

목표 버전: `v0.9.0`

- PR 1: 최상위 `report.md` 추가
- PR 2: 최종 링크, 문서, 프로젝트 구조 검수

완료 기준:

- `report.md`가 전체 개편, Rust 포팅 결과, 남은 제약, 후속 작업을 요약한다.
- 최종 문서 링크가 깨지지 않는다.
- 최종 minor release가 publish된다.
