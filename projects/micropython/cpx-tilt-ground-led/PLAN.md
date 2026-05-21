# CPX Tilt Ground LED 개발 계획

## 목표

- Adafruit Circuit Playground Express를 바닥과 평행하게 눕힌다.
- 사용자가 보드를 한쪽으로 기울이면, 기울어진 쪽 중 땅과 가까운 방향의 NeoPixel LED를 켠다.
- 단순 표시에서 시작해 이후 반응 속도, 점수, 성공/실패 조건을 추가할 수 있는 틸트 게임 기반을 만든다.

## 런타임 결정

- 대상 보드는 Adafruit Circuit Playground Express다.
- 이 저장소 규칙상 Circuit Playground Express는 CircuitPython 우선으로 다룬다.
- 보드 배포 파일은 `board/code.py`와 `adafruit_circuitplayground` API를 기준으로 설계한다.
- 사용자가 말한 MicroPython 개발 요구는 게임 판단 로직을 MicroPython 호환 순수 Python으로 유지하는 방식으로 반영한다.
- 실제 MicroPython 펌웨어로 CPX를 구동하려면 accelerometer와 NeoPixel 접근 API가 달라질 수 있으므로 별도 하드웨어 어댑터가 필요하다.

## 프로젝트 구조

```text
projects/micropython/cpx-tilt-ground-led/
├── pyproject.toml
├── README.md
├── PLAN.md
├── RUN_ON_CPX.md
├── board/
│   └── code.py              # 보드 배포용 CircuitPython 진입점
├── src/
│   └── tilt_ground_led/
│       ├── __init__.py
│       └── logic.py         # 호스트 테스트 가능한 게임 판단 로직
└── tests/
    └── test_logic.py        # uv/pytest 테스트
```

## 핵심 설계

- 가속도 센서에서 `x`, `y`, `z` 값을 읽는다.
- 보드를 눕힌 상태에서는 `x`, `y` 평면의 중력 방향을 사용해 낮아진 방향을 계산한다.
- `x`, `y` 벡터의 크기가 너무 작으면 보드가 거의 수평인 상태로 보고 LED를 끄거나 중앙 상태 색을 표시한다.
- 방향 각도를 10개 구간으로 나누어 Circuit Playground Express의 NeoPixel 10개 중 하나를 선택한다.
- LED가 빠르게 흔들리지 않도록 데드존과 간단한 히스테리시스를 둔다.

## 호스트 테스트 전략

- `uv`는 보드 런타임을 대체하지 않고 순수 로직 검증에만 사용한다.
- 테스트 대상은 다음 함수로 분리한다.
  - `tilt_strength(x, y)`: 수평면 기울기 강도 계산
  - `tilt_angle(x, y)`: 기울어진 방향 각도 계산
  - `select_led(x, y, threshold)`: 켤 LED 인덱스 또는 `None` 반환
  - `apply_hysteresis(previous, current, strength)`: 흔들림 완화
- `board`, `digitalio`, `neopixel`, `adafruit_circuitplayground`는 순수 로직에서 import하지 않는다.
- 테스트 명령은 `uv run pytest`를 기준으로 한다.

## 보드 구현 계획

1. `src/tilt_ground_led/logic.py`에 LED 선택 순수 로직을 작성한다. 완료
2. `tests/test_logic.py`에 대표 기울기 입력과 LED 선택 결과 테스트를 작성한다. 완료
3. `board/code.py`에서 `adafruit_circuitplayground.cp.acceleration`을 읽는다. 완료
4. `board/code.py`에서 순수 로직 결과를 NeoPixel 출력으로 변환한다. 완료
5. 짧은 주기 루프와 `time.monotonic()` 기반 갱신으로 긴 blocking sleep을 피한다. 완료
6. 실제 보드에서 LED 방향이 물리 배치와 맞는지 확인하고, 필요하면 인덱스 오프셋과 방향 반전을 보정한다. 남음

## 게임 확장 아이디어

- 목표 LED를 랜덤으로 제시하고 사용자가 보드를 그 방향으로 기울이면 점수를 준다.
- 제한 시간 안에 목표 방향을 맞히는 라운드 구조를 추가한다.
- 성공은 초록색, 실패는 빨간색, 대기는 약한 흰색으로 표시한다.
- 난이도가 올라갈수록 허용 각도와 반응 시간을 줄인다.

## 확인해야 할 하드웨어 가정

- Circuit Playground Express에는 BLE/Wi-Fi가 없으므로 네트워크 기능은 사용하지 않는다.
- 배터리 사용 시 밝기를 낮춰 전류 사용량을 제한한다.
- NeoPixel 밝기와 센서 샘플링 주기는 메모리와 전력 사용을 고려해 작게 시작한다.
- 실제 보드 LED 인덱스 방향은 책상 위에서 수동 보정한다.

## 다음 작업

1. 연결된 보드와 배포 방식을 확인한 뒤 보드에 복사한다.
2. 실제 LED 방향을 확인한다.
3. 방향이 반대로 보이면 `board/code.py`의 `X_SIGN`, `Y_SIGN`을 보정한다.
4. LED 인덱스가 회전되어 보이면 `ANGLE_OFFSET_DEGREES`를 36도 단위로 보정한다.
