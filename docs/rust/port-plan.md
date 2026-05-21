# 저장소 Rust 확장 및 CPX 폭탄 해체 게임 포팅 계획

## 목적

현재 저장소는 MicroPython/CircuitPython 중심의 보드 실험 저장소다. 이 계획은 저장소 범위를 Rust 기반 컴파일 펌웨어까지 확장하고, 첫 사례로 `cpx-bomb-defuse` 게임을 Adafruit Circuit Playground Express(CPX)에 Rust 펌웨어로 포팅하는 것을 목표로 한다.

Rust 포팅은 `CIRCUITPY/code.py`를 바꾸는 작업이 아니라, CPX에 올라가는 펌웨어 자체를 교체하는 작업이다. 따라서 이 문서는 특정 게임만의 구현 계획이 아니라 저장소의 장기 구조를 바꿀 수 있는 전환 계획이다.

```text
CircuitPython 방식:
code.py -> CircuitPython 인터프리터가 실행

Rust 방식:
Rust 코드 -> ARM Cortex-M0+ 펌웨어 -> UF2 -> CPLAYBOOT에 복사
```

## 대상 하드웨어

- 보드: Adafruit Circuit Playground Express
- MCU: ATSAMD21G18, ARM Cortex-M0+
- 런타임: `no_std` Rust bare-metal 펌웨어
- 배포 방식: UF2 bootloader를 통한 `.uf2` 복사

## 저장소 범위 변경

이 계획을 실행하면 저장소는 더 이상 MicroPython/CircuitPython 전용 저장소가 아니다. 저장소는 같은 보드 실험을 여러 런타임으로 구현하고 비교하는 구조로 확장된다.

예상 범위:

- MicroPython 프로젝트
- CircuitPython 프로젝트
- Rust bare-metal 펌웨어 프로젝트
- 추후 Arduino C++ 또는 MakeCode 실험

핵심 원칙:

- 보드 실험 단위는 유지한다.
- 런타임별 배포 방식 차이를 명확히 문서화한다.
- 같은 게임을 여러 런타임으로 구현할 수 있도록 프로젝트 경계를 분리한다.
- 기존 Python 프로젝트는 유지하고, Rust 포팅은 별도 프로젝트로 추가한다.

## 디렉터리 구조 개편안

현재 구조:

```text
projects/
├── cpx-bomb-defuse/
└── cpx-tilt-ground-led/
```

단기 개편안:

```text
projects/
├── micropython/
│   ├── cpx-bomb-defuse/
│   └── cpx-tilt-ground-led/
└── rust-embedded/
    └── cpx-bomb-defuse/
```

장점:

- 기존 `projects/` 아래 실험 성격을 유지한다.
- Python과 Rust 프로젝트를 명확히 분리한다.
- 같은 게임 이름을 런타임별로 재사용할 수 있다.

단점:

- 기존 경로가 바뀌므로 README, 배포 명령, PR 기록에서 경로 변경이 발생한다.
- 한 번에 이동하면 diff가 커진다.

대안 구조:

```text
projects/
├── cpx-bomb-defuse/
│   ├── circuitpython/
│   └── rust-embedded/
└── cpx-tilt-ground-led/
    └── circuitpython/
```

장점:

- 같은 게임의 여러 구현을 한 폴더 안에서 비교하기 쉽다.
- 게임 중심으로 문서를 구성하기 좋다.

단점:

- 런타임별 도구 설정이 섞이기 쉽다.
- `Cargo.toml`, `pyproject.toml`, `uv.lock` 같은 파일 배치 규칙이 복잡해질 수 있다.

추천 구조:

```text
projects/
├── micropython/
└── rust-embedded/
```

이유:

- 현재 저장소는 여러 작은 보드 프로젝트를 다루는 monorepo 성격이다.
- 런타임마다 빌드/테스트/배포 방식이 크게 다르다.
- CI나 skill 규칙을 런타임별로 나누기 쉽다.
- 추후 Arduino C++가 들어와도 `projects/arduino/`로 확장하기 쉽다.

이 구조는 초기 권장안이다. Rust bring-up 과정에서 보드별 공통 crate, 공통 HAL 래퍼, 여러 런타임 간 공유 로직이 필요해지면 구조를 다시 조정할 수 있다.

## 점진적 마이그레이션 계획

한 번에 전체 구조를 바꾸지 않고 단계적으로 진행한다.

### 1단계: 새 Rust 프로젝트만 분리

- 기존 Python 프로젝트 경로는 유지한다.
- 새 Rust 프로젝트만 `projects/rust-embedded/cpx-bomb-defuse/`에 만든다.
- 문서에서 Python 구현은 기존 경로, Rust 구현은 새 경로로 안내한다.

완료 기준:

- 기존 Python 배포 명령이 깨지지 않는다.
- Rust bring-up 작업을 별도 경로에서 시작할 수 있다.

### 2단계: Python 프로젝트 이동 여부 결정

Rust bring-up이 성공한 뒤 기존 Python 프로젝트를 `projects/micropython/` 아래로 옮길지 결정한다.

이동한다면:

```text
projects/micropython/cpx-bomb-defuse/ -> projects/micropython/cpx-bomb-defuse/
projects/micropython/cpx-tilt-ground-led/ -> projects/micropython/cpx-tilt-ground-led/
```

함께 바꿀 것:

- README 링크
- 배포 명령
- 테스트 명령
- skill 문서의 프로젝트 구조 설명
- 릴리즈 노트에서 경로 변경 명시

### 3단계: 공통 문서 정리

- 저장소 최상단 README를 런타임 중립적으로 수정한다.
- Python/CircuitPython 가이드는 `docs/python.md` 또는 기존 문서로 유지한다.
- Rust 가이드는 `docs/rust.md`로 분리한다.
- 보드별 공통 정보는 `docs/boards/`로 이동을 검토한다.

### 4단계: CI와 도구 분리

- Python 프로젝트: `uv run pytest`, `uv run ruff check .`
- Rust 프로젝트: `cargo test`, `cargo build --release`, UF2 생성 확인
- 각 런타임별 검증 명령을 README에 명확히 적는다.

## 현재 경로 유지 시 임시 규칙

구조 변경 전까지는 다음 규칙을 따른다.

- 기존 Python 프로젝트는 `projects/<project-name>/`에 둔다.
- 새 Rust 프로젝트는 `projects/rust-embedded/<project-name>/`에 둔다.
- 새 계획/전략 문서는 저장소 최상단에 둔다.
- 게임별 세부 계획은 각 프로젝트 폴더에 둔다.

## 왜 Rust로 옮기는가

- 버튼 입력과 LED 업데이트를 더 짧은 주기로 제어할 수 있다.
- `cp.play_file()` 같은 blocking API 의존을 줄일 수 있다.
- 게임 루프, 타이머, 입력 처리, 상태 전이를 더 명시적으로 설계할 수 있다.
- 컴파일 타임에 타입/상태 오류를 더 많이 잡을 수 있다.

## 주요 제약

- CPX는 RAM/Flash가 작다. `std`는 사용할 수 없고 `no_std`로 작성해야 한다.
- CircuitPython의 `adafruit_circuitplayground` API는 사용할 수 없다.
- NeoPixel, 버튼, 스피커, 센서, 타이머를 Rust HAL 수준에서 직접 제어해야 한다.
- 현재 WAV 재생은 Rust 1차 목표에서 제외한다. CPX에서 WAV 디코딩/출력은 구현 비용과 blocking 문제가 크다.
- Rust 펌웨어를 올리면 `CIRCUITPY` 기반 Python 게임은 실행되지 않는다. 다시 Python으로 돌아가려면 CircuitPython UF2를 다시 플래시해야 한다.

## 기술 선택

1차 후보:

- `atsamd-rs`
- `circuit_playground_express` crate
- `panic-halt` 또는 동등한 panic handler
- `embedded-hal` 계열 trait

빌드 산출물:

- `.elf`
- `.bin`
- `.uf2`

로컬 도구 후보:

- Rust target: `thumbv6m-none-eabi`
- UF2 변환: `uf2conv.py` 또는 Rust 생태계의 UF2 변환 도구

## 구현 범위

### 1차 목표

WAV 없이 다음 기능만 Rust로 구현한다.

- 대기 화면: 파란 LED 1개가 0.5초마다 이동
- 게임 시작: A 또는 B 버튼
- 입력 판정:
  - 파랑: A
  - 주황: B
  - 보라: A+B 동시 입력
- 카운트다운:
  - 레벨 1: LED 한 칸당 5초
  - 레벨마다 0.25초씩 감소
  - 최소 LED 한 칸당 0.5초
- 째깍 피드백: WAV 대신 짧은 tone 또는 LED pulse
- 성공 피드백: 상승 tone + 초록 LED
- 실패 피드백: 낮은 tone + 빨간 LED 점멸
- 점수/레벨:
  - 5점마다 레벨 +1
  - 실패 시 점수 0

### 2차 목표

- 가속도 센서 기반 보너스 입력 또는 흔들기 리셋
- 슬라이드 스위치로 난이도 모드 변경
- 터치 패드 입력 확장
- 비동기 또는 타이머 인터럽트 기반 입력 샘플링

### 3차 목표

- WAV 또는 간단한 PCM 샘플 재생 검토
- 현재 `tick*.wav`, `boom.wav`를 Rust 펌웨어에 포함하거나 외부 flash에서 읽는 구조 검토
- 파일 기반 오디오가 어렵다면 procedural sound로 폭발음 합성

## 단계별 계획

### 0. 안전 준비

- 현재 CircuitPython UF2 다운로드 경로를 문서화한다.
- CPX를 `CPLAYBOOT` 모드로 진입시키는 절차를 문서화한다.
- Rust 펌웨어 배포 전 현재 `CIRCUITPY` 내용을 백업한다.
- 보드 복구 절차를 README에 적는다.

### 1. Rust 프로젝트 골격 추가

예상 구조:

```text
projects/rust-embedded/cpx-bomb-defuse/
├── README.md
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

순수 게임 로직은 `game.rs`로 분리하고, 가능하면 호스트 테스트 가능한 crate 구조를 사용한다.

### 2. 최소 펌웨어 bring-up

- 빌드가 되는 빈 펌웨어 작성
- 보드 LED 또는 NeoPixel 1개 점등
- UF2 생성
- `CPLAYBOOT`에 복사해 실제 보드에서 확인

완료 기준:

- Rust 펌웨어가 CPX에서 실행된다.
- 대기 LED 1개를 제어할 수 있다.

### 3. NeoPixel 링 제어

- 10개 NeoPixel 색상 업데이트
- 밝기 제한
- 대기 애니메이션 구현

완료 기준:

- 파란 LED가 0.5초마다 한 칸씩 이동한다.

### 4. 버튼 입력 처리

- A/B 버튼 polling
- A+B 동시 입력 window 구현
- 짧은 입력 누락 최소화

완료 기준:

- A, B, A+B 입력이 구분된다.
- tick/tone 처리 중에도 입력 누락이 Python 버전보다 줄어든다.

### 5. 게임 로직 포팅

- 레벨 계산
- 카운트다운 속도 계산
- 성공/실패 판정
- 점수 초기화

완료 기준:

- Python 버전과 동일한 규칙으로 라운드가 진행된다.

### 6. 사운드 구현

1차는 WAV 대신 tone으로 구현한다.

- tick tone
- 성공 tone
- 실패 tone

완료 기준:

- 라운드 중 tick 피드백이 난다.
- 성공/실패 소리가 구분된다.

### 7. 배포/복구 문서화

- Rust UF2 배포 절차
- CircuitPython 복구 절차
- Python 버전과 Rust 버전의 기능 차이
- 알려진 제한사항

## 검증 계획

호스트 테스트:

- 레벨 계산
- 입력 액션 판정
- 카운트다운 시간 계산
- 점수 상태 전이

보드 테스트:

- UF2 플래시 성공
- 대기 LED 애니메이션
- A/B/A+B 입력
- 레벨 상승
- 실패 후 리셋
- CircuitPython 복구

## 위험 요소와 대응

| 위험 | 영향 | 대응 |
| --- | --- | --- |
| Rust 보드 지원 API 차이 | bring-up 지연 | 최소 LED 점등부터 단계적으로 확인 |
| NeoPixel 타이밍 문제 | LED 표시 오류 | 기존 atsamd-rs 예제와 드라이버 우선 활용 |
| 버튼 입력 누락 | 게임성 저하 | 입력 polling 주기와 동시 입력 window 조정 |
| WAV 재생 난도 | 일정 증가 | 1차 목표에서는 tone 기반으로 대체 |
| 펌웨어 교체로 Python 앱 미실행 | 사용자 혼란 | 복구 절차와 배포 모드 명확화 |

## 저장소 이름 변경 검토

기존 이름 `micropython`은 MicroPython/CircuitPython 중심에는 적합하지만, Rust 펌웨어까지 포함하면 범위가 좁게 느껴진다.

### 후보

1. `embedded-playground`
   - 장점: 가장 넓고 기술 중립적이다.
   - 단점: 너무 일반적이다.

2. `microcontroller-playground`
   - 장점: 보드/펌웨어 실험 저장소라는 의미가 명확하다.
   - 단점: 이름이 길다.

3. `circuit-playground-lab`
   - 장점: 현재 CPX 중심 작업과 잘 맞는다.
   - 단점: Adafruit Circuit Playground 계열에 묶이는 느낌이 있다.

4. `embedded-games-playground`
   - 장점: 현재 게임 중심 실험과 잘 맞는다.
   - 단점: 센서 로깅/IoT 실험까지 포함하기에는 좁다.

5. `board-playground`
   - 장점: 짧고 다양한 보드 실험을 담기 쉽다.
   - 단점: 임베디드/마이크로컨트롤러 맥락이 약하다.

### 추천

추천 이름은 `microcontroller-playground`다.

이유:

- MicroPython, CircuitPython, Rust, Arduino C++를 모두 포괄한다.
- CPX뿐 아니라 Pico, ESP32, SAMD21 계열 등 다른 보드로 확장하기 쉽다.
- 현재 저장소의 “작은 보드에서 게임 혹은 기능을 실험한다”는 목적과 가장 잘 맞는다.

차선 추천은 `embedded-playground`다. 더 넓은 임베디드 실험까지 갈 계획이면 이 이름이 낫다.

## 저장소 이름 변경 작업 계획

상태: GitHub repository 이름은 `microcontroller-playground`로 변경했다. 로컬 디렉터리 이름은 개발자 환경에 따라 다를 수 있으므로 문서에서는 절대 경로 대신 저장소 루트를 기준으로 안내한다.

1. GitHub repository 이름 변경
2. 로컬 remote URL 확인 및 필요 시 갱신
3. README 제목과 설명 변경
4. AGENTS.md와 skill 설명에서 `micropython` 표현 정리
5. 워크플로와 문서 링크 확인
6. 기존 릴리즈/태그는 유지
7. 변경 사항을 `chore:` 커밋으로 반영

## 실행 우선순위

1. Rust 최소 펌웨어 bring-up
2. NeoPixel 대기 애니메이션
3. 버튼 입력 처리
4. Python 게임 로직과 동일한 상태 전이 구현
5. tone 기반 사운드 구현
6. README와 복구 절차 정리
7. 저장소 이름 변경 여부 결정
