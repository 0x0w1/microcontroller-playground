# CPX Tilt Ground LED

Adafruit Circuit Playground Express를 눕힌 상태에서 기울이면, 땅과 가까워지는 방향의 NeoPixel LED가 켜지는 틸트 게임 프로젝트다.

## 문서

- [개발 계획](./PLAN.md)
- [CPX 구동 가이드](./RUN_ON_CPX.md)

## 구조

```text
projects/micropython/cpx-tilt-ground-led/
├── board/
│   └── code.py
├── src/
│   └── tilt_ground_led/
│       └── logic.py
├── tests/
│   └── test_logic.py
├── PLAN.md
├── RUN_ON_CPX.md
├── README.md
├── pyproject.toml
└── uv.lock
```

## 개발 방식

- `uv`로 호스트 개발 환경과 테스트를 관리한다.
- 게임 판단 로직은 `src/tilt_ground_led/logic.py`에 두고 `uv run pytest`로 검증한다.
- 보드 진입점과 하드웨어 접근 코드는 `board/`에 둔다.
- Circuit Playground Express는 CircuitPython 우선 보드이므로 실제 배포 코드는 `code.py`와 `adafruit_circuitplayground` API를 기준으로 계획한다.
- MicroPython 호환이 필요한 로직은 하드웨어 API를 직접 import하지 않는 순수 Python으로 유지한다.

## 명령

```bash
cd projects/micropython/cpx-tilt-ground-led
uv sync --dev
uv run pytest
uv run ruff check .
```

## 보드 실행 요약

1. Circuit Playground Express에 CircuitPython을 설치한다.
2. 보드를 USB로 연결해 `CIRCUITPY` 드라이브가 보이게 한다.
3. `board/code.py`를 `CIRCUITPY/code.py`로 복사한다.
4. `src/tilt_ground_led/` 폴더를 `CIRCUITPY/tilt_ground_led/`로 복사한다.
5. 보드를 책상 위에 눕히고 기울여 가까운 쪽 LED가 켜지는지 확인한다.

자세한 절차와 보정 방법은 [CPX 구동 가이드](./RUN_ON_CPX.md)를 따른다.
