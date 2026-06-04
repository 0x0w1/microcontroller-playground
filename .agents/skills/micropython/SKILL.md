---
name: micropython
description: 이 저장소에서 MicroPython 또는 CircuitPython 프로젝트를 설계, 구현, 수정, 리뷰, 문서화할 때 사용한다. 특히 projects/micropython 아래 Circuit Playground Express 프로젝트, 임베디드 게임, 장난감, 센서 데이터 로깅, IoT 실험, 교육용 예제, 보드 초기 bring-up, 하드웨어 상호작용 코드에 사용한다. Codex가 보드 프로젝트를 설계하거나, main.py/code.py를 작성하거나, MicroPython과 CircuitPython API 중 선택하거나, 테스트 가능한 로직과 하드웨어 코드를 분리하거나, 마이크로컨트롤러 제약을 고려해야 할 때 사용한다.
---

# MicroPython

## 기본 워크플로

1. 코드를 작성하기 전에 대상 보드, 런타임, 주변 장치, 보드 설치 방식을 식별한다.
2. 개발 작업은 `develop`에서 `feature/...`, `fix/...`, `chore/...` 브랜치를 만들어 수행하고, 완료 후 GitHub PR을 통해 `develop`에 merge/sync 한다.
3. 작업 브랜치 커밋 메시지는 브랜치 종류에 맞춰 자동 작성한다. `feature/...`는 `feat: `, `fix/...`는 `fix: `, `chore/...`는 `chore: `로 시작한다.
4. 사용자가 다른 런타임을 명시하지 않으면 Circuit Playground Express는 CircuitPython 우선 보드로 다룬다.
5. 정확성에 영향을 주는 하드웨어 가정은 결과물에 명확히 적는다. 예: 핀, 센서, 라이브러리, 저장 공간, 전원, 연결 방식, 필요한 파일.
6. 보드 코드는 작고, 상태가 명확하며, 예측 가능하게 유지한다. 명시적인 루프, 단순한 상태 머신, 짧은 헬퍼 함수를 선호한다.
7. 가능한 경우 순수 로직과 하드웨어 접근을 분리해 게임 규칙, 센서 변환, 데이터 포맷팅을 호스트에서 리뷰하거나 `uv`로 테스트할 수 있게 한다.
8. 대상 보드가 명확히 지원하지 않는 한 CPython 전용 패키지, OS 가정, 스레드, 큰 메모리 할당, 동적 import, 과한 추상화를 피한다.
9. 호스트 테스트와 개발 도구 실행은 `uv`를 우선 사용한다. `uv`는 보드 런타임을 대체하지 않으며, 순수 로직 검증과 린트/포맷/타입 체크 같은 개발 작업에 사용한다.
10. 계획, 가이드, 보드 설치 메모, 사용법 같은 문서 산출물은 사용자가 다른 형식을 명시하지 않는 한 반드시 `.md` 파일로 만든다.
11. 사용자가 연결된 장치와 원하는 작업을 확인하지 않은 상태에서는 펌웨어 플래시, 마운트된 보드로 파일 복사, 시리얼 연결을 수행하지 않는다.

## 프로젝트 경계

- 파일 생성/수정/삭제는 저장소 루트 내부의 프로젝트 파일로 제한한다.
- 이 저장소의 원격 GitHub PR/브랜치 작업, `/tmp` 계열 임시 경로 사용, 보드 설치 의도가 확인된 `/Volumes/CIRCUITPY` 쓰기는 프로젝트 작업으로 간주한다.
- 저장소 바깥 경로, 상위 디렉토리, 사용자 홈, 전역 설정, 다른 저장소나 `/Volumes/CIRCUITPY` 외 마운트 볼륨을 수정해야 하면 대상 경로와 이유를 먼저 보고하고 사용자 허가를 받은 뒤 진행한다.

## 런타임 선택

- Circuit Playground Express와 Circuit Playground Bluefruit 작업은 기본적으로 CircuitPython을 사용한다.
- Raspberry Pi Pico/Pico W, ESP32, STM32처럼 사용자가 MicroPython 펌웨어를 선택한 보드는 MicroPython을 사용한다.
- Circuit Playground Express와 함께 BLE 또는 Wi-Fi 요구가 나오면 Express에는 내장 BLE/Wi-Fi가 없음을 알리고 가능한 대안을 제안한다. 예: BLE는 Circuit Playground Bluefruit, Wi-Fi는 네트워크 지원 보드, 또는 USB serial, IR, 호스트 브리지.
- 코드를 포팅할 때는 `machine`과 CircuitPython 라이브러리가 서로 호환된다고 가정하지 말고 API를 의도적으로 변환한다.

## 프로젝트 구조

저장소에 더 강한 관례가 없으면 새 Python 계열 보드 프로젝트는 `projects/micropython/` 아래에 이 기본 구조를 사용한다.

```text
projects/micropython/<project-name>/
├── README.md
├── code.py or main.py
├── logic.py          # CPython에서도 테스트 가능한 순수 로직
├── hardware.py       # board, machine, digitalio, neopixel 등 하드웨어 접근
├── lib/              # 프로젝트 로컬 라이브러리가 필요할 때만 사용
└── tests/            # 순수 로직의 호스트 테스트가 유용할 때 사용
```

CircuitPython에서는 `code.py`를 우선한다. MicroPython에서는 `main.py`를 우선하고, `boot.py`는 메인 프로그램보다 먼저 실행되어야 하는 부팅 단계 설정이 정말 필요할 때만 사용한다.

## 보드 설치 방식 판별

사용자가 "보드 설치", "보드 반영", "CPX에 올려줘", "장치에서 실행"처럼 장치 반영 의도를 말하면 먼저 대상 프로젝트를 판별한다.

- 대상이 `projects/micropython/` 아래이면 CircuitPython 파일 복사로 처리한다.
- `code.py`, `main.py`, `src/<package>/`, `lib/`, WAV 에셋을 지정하면 CircuitPython 파일 복사로 처리한다.
- 프로젝트 이름이 `projects/micropython/`과 `projects/rust-embedded/` 양쪽에 있거나 대상이 불명확하면, 장치에 쓰기 전에 기술스택이나 경로를 확인한다.
- 기술스택이 판별되어도 연결된 보드와 실제 설치 의도를 확인하기 전에는 `CIRCUITPY`, `CPLAYBOOT`, 시리얼 장치에 접근하지 않는다.

## CPX CircuitPython 파일 복사

Circuit Playground Express의 Python 계열 보드 설치는 `CIRCUITPY` 드라이브에 파일을 복사하는 방식이다. Rust 펌웨어처럼 `CPLAYBOOT`에 UF2를 복사하지 않는다.

1. 사용자가 연결된 CPX와 CircuitPython 파일 설치 의도를 확인하기 전에는 `/Volumes/CIRCUITPY`에 쓰지 않는다.
2. 보드가 CircuitPython 모드로 마운트되어 `CIRCUITPY` 드라이브가 보이는지 확인한다. macOS 기본 경로는 `/Volumes/CIRCUITPY`다.
3. 프로젝트의 `board/code.py`를 `CIRCUITPY/code.py`로 복사한다.
4. 프로젝트 패키지 폴더는 `CIRCUITPY` 루트에 복사한다. 예: `src/<package>/` -> `CIRCUITPY/<package>/`.
5. WAV, 이미지, 설정 파일 같은 에셋이 있으면 README의 파일 구조에 맞춰 `CIRCUITPY` 루트나 지정 폴더에 복사한다.
6. 복사 뒤 `sync`를 실행하고, CPX가 `code.py`를 자동 재실행하는지 확인한다.
7. 보드 확인 전에는 `uv` 테스트와 파일 복사 여부만 검증했다고 명확히 말한다.

Rust 펌웨어가 올라가 있어 `CIRCUITPY`가 보이지 않으면 CircuitPython UF2로 복구한 뒤 Python 파일을 설치해야 한다.

## `uv` 기반 호스트 테스트

- 저장소 또는 프로젝트 루트에 `pyproject.toml`이 있으면 `uv sync --dev`로 개발 의존성을 맞춘다.
- 순수 로직 테스트는 `uv run pytest`로 실행한다.
- 린트가 설정되어 있으면 `uv run ruff check .`를 우선 사용한다.
- `uv` 테스트 대상은 계산, 상태 전이, 입력 해석, 출력 결정, 데이터 포맷팅처럼 CPython에서 실행 가능한 코드로 제한한다.
- `machine`, `board`, `digitalio`, `neopixel`, `adafruit_circuitplayground` 같은 하드웨어 API는 테스트 대상 순수 로직에서 직접 import하지 않는다.
- 보드 진입점인 `code.py` 또는 `main.py`는 설정, 하드웨어 초기화, 짧은 이벤트 루프 조립에 집중하고, 테스트 가능한 판단은 `logic.py` 같은 작은 모듈에 둔다.
- 하드웨어 동작, 메모리 사용량, 타이밍, 핀 매핑은 `uv`로 검증됐다고 간주하지 말고 실제 보드에서 별도로 확인한다.
- 새 프로젝트에서 호스트 테스트가 유용하면 다음 명령을 기준으로 안내한다.

```bash
uv sync --dev
uv run pytest
uv run ruff check .
```

## 코드 규칙

- 반응성이 필요한 루프에서는 긴 blocking sleep 대신 monotonic time 확인을 사용한다.
- 버튼, 터치 패드, 노이즈가 있는 센서 입력에는 디바운스를 고려한다.
- 메모리 사용을 제한한다. 끝없이 커지는 로그, 큰 리스트, 재귀 코드, 빠른 루프 안의 반복 할당을 피한다.
- 유용한 경우 NeoPixel 상태 색상이나 시리얼 메시지처럼 실패 상태를 보드에서 확인할 수 있게 만든다.
- 핀, 타이밍, 임계값, 색상, 샘플링 주기, 보정값 같은 상수는 파일 상단에 모은다.
- 주석은 뻔한 Python 동작보다 하드웨어 가정이나 타이밍 선택을 설명할 때 사용한다.
- 완성된 프로젝트 파일을 만들 때는 짧은 보드 설치 메모를 포함한다.

## 참고 문서

작업에 필요한 참고 문서만 읽는다.

- `references/circuit-playground-express.md`: Circuit Playground Express 기능, 제약, CircuitPython 패턴.
- `references/project-patterns.md`: 임베디드 게임 루프, 장난감, 센서 로깅, IoT 실험, 교육용 예제 패턴.
