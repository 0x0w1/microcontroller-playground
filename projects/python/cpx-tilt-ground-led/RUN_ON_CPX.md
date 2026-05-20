# CPX 구동 가이드

이 문서는 `cpx-tilt-ground-led` 프로젝트를 Adafruit Circuit Playground Express에 복사해 실행하는 절차를 설명한다.

## 준비물

- macOS가 설치된 Mac
- Adafruit Circuit Playground Express
- 데이터 전송이 가능한 USB 케이블
- CircuitPython이 설치된 CPX
- 이 저장소의 `projects/python/cpx-tilt-ground-led/board/code.py` 파일
- 이 저장소의 `projects/python/cpx-tilt-ground-led/src/tilt_ground_led/` 폴더

## 중요한 전제

- Circuit Playground Express는 이 저장소에서 CircuitPython 우선 보드로 다룬다.
- 보드 실행 파일은 `code.py`를 사용한다.
- 게임 판단 로직은 MicroPython 계열로 옮기기 쉽도록 순수 Python으로 작성되어 있지만, 현재 보드 실행 코드는 `adafruit_circuitplayground` API를 사용하는 CircuitPython 코드다.
- CPX에는 BLE/Wi-Fi가 없으므로 네트워크 기능은 사용하지 않는다.

## 호스트에서 먼저 확인하기

macOS 터미널에서 저장소 루트로 이동한 뒤 실행한다.

```bash
cd projects/python/cpx-tilt-ground-led
uv sync --dev
uv run pytest
uv run ruff check .
```

`pytest`는 기울기 계산과 LED 선택 로직만 검증한다. 실제 LED 방향, 센서 값, 밝기, 타이밍은 보드에서 확인해야 한다.

## 보드에 복사하기

1. CPX를 USB로 연결한다.
2. Finder 사이드바 또는 데스크탑에 `CIRCUITPY` 드라이브가 보이는지 확인한다.
3. 터미널에서 `/Volumes/CIRCUITPY`가 존재하는지 확인한다.

```bash
ls /Volumes/CIRCUITPY
```

4. 저장소 루트에서 아래 명령으로 파일을 복사한다.

```bash
cd /Users/0x0w1/Documents/Personals/micropython-playground
cp projects/python/cpx-tilt-ground-led/board/code.py /Volumes/CIRCUITPY/code.py
rm -rf /Volumes/CIRCUITPY/tilt_ground_led
cp -R projects/python/cpx-tilt-ground-led/src/tilt_ground_led /Volumes/CIRCUITPY/tilt_ground_led
sync
```

5. Finder에서 `CIRCUITPY` 드라이브를 열어 파일이 복사되었는지 확인한다.
6. 최종 보드 파일 구조가 아래처럼 되었는지 확인한다.

```text
/Volumes/CIRCUITPY/
├── code.py
└── tilt_ground_led/
    ├── __init__.py
    └── logic.py
```

## 실행 방법

1. 파일 복사가 끝나면 CPX가 자동으로 `code.py`를 다시 실행한다.
2. 보드를 책상 위에 평평하게 눕힌다.
3. 한쪽을 천천히 들어 올려 기울인다.
4. 땅과 가까워지는 방향의 NeoPixel 하나가 초록색으로 켜지는지 확인한다.
5. 거의 수평으로 돌아오면 LED가 꺼진다.

## 방향 보정

보드 LED 배치와 센서 축 방향은 실제 보드 방향에 따라 체감이 다를 수 있다. LED가 기대한 방향과 다르면 `board/code.py`의 상수를 조정한다.

```python
ANGLE_OFFSET_DEGREES = 0.0
X_SIGN = 1
Y_SIGN = 1
```

- LED가 한 칸씩 돌아간 위치에서 켜지면 `ANGLE_OFFSET_DEGREES`를 36도 단위로 조정한다.
- 좌우가 반대로 보이면 `X_SIGN = -1`로 바꾼다.
- 위아래가 반대로 보이면 `Y_SIGN = -1`로 바꾼다.
- 기울였는데 너무 쉽게 켜지면 `TILT_THRESHOLD`를 올린다.
- 기울였는데 잘 켜지지 않으면 `TILT_THRESHOLD`를 낮춘다.

## 밝기와 전원

기본 밝기는 배터리 사용과 눈부심을 고려해 낮게 설정되어 있다.

```python
BRIGHTNESS = 0.12
ACTIVE_COLOR = (0, 40, 0)
```

- 더 밝게 보려면 `BRIGHTNESS`를 조금 올린다.
- USB 전원이 아닌 배터리 사용 시에는 밝기를 낮게 유지한다.

## 문제가 있을 때

- `CIRCUITPY` 드라이브가 보이지 않으면 CircuitPython 설치 상태와 USB 케이블을 확인한다.
- macOS에서 드라이브 경로는 일반적으로 `/Volumes/CIRCUITPY`다. 보이지 않으면 `ls /Volumes`로 확인한다.
- 모든 LED가 꺼져 있으면 보드가 거의 수평이거나 `TILT_THRESHOLD`가 너무 높을 수 있다.
- 코드가 멈추면 Mu Editor 또는 macOS 시리얼 콘솔에서 에러 메시지를 확인한다.
- `ImportError`가 나면 `tilt_ground_led/` 폴더가 `CIRCUITPY` 루트에 복사되었는지 확인한다.

## macOS 시리얼 콘솔 확인

CPX가 USB 시리얼 장치로 잡히면 macOS에서 `/dev/tty.usbmodem*` 장치가 보인다.

```bash
ls /dev/tty.usbmodem*
```

장치가 보이면 `screen`으로 콘솔을 열 수 있다.

```bash
screen /dev/tty.usbmodemXXXX 115200
```

`XXXX`는 실제 장치 이름에 맞게 바꾼다. `screen`을 종료할 때는 `Ctrl-A`를 누른 뒤 `K`, `Y` 순서로 입력한다.
