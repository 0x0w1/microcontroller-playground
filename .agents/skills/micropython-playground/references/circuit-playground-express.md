# Circuit Playground Express 참고 문서

## 기본 런타임

Circuit Playground Express의 기본 런타임은 CircuitPython으로 둔다. 입문자 친화적인 예제와 빠른 프로젝트에서는 고수준 `adafruit_circuitplayground` API를 우선 사용한다.

```python
from adafruit_circuitplayground import cp
```

고수준 `cp` API만으로 부족할 때만 더 낮은 수준의 CircuitPython 라이브러리를 사용한다.

## 내장 하드웨어

Circuit Playground Express는 일반적으로 다음 기능을 제공한다.

- NeoPixel RGB LED 10개
- A/B 버튼
- 슬라이드 스위치
- 정전식 터치 패드
- 조도 센서
- 온도 센서
- 가속도 센서
- 마이크 입력
- 스피커
- 적외선 송수신
- GPIO, 아날로그 입력, PWM, I2C, UART에 활용할 수 있는 악어 클립 친화 패드

배선에 따라 정확성이 달라지는 답변에서는 정확한 핀이나 API 세부사항을 확인한 뒤 사용한다.

## 연결 제약

Circuit Playground Express에는 내장 BLE나 Wi-Fi가 없다. 무선 요구사항이 있으면 다음 기준을 사용한다.

- BLE가 필요하면 Circuit Playground Bluefruit를 우선 제안한다.
- Wi-Fi가 필요하면 ESP32나 Pico W 같은 네트워크 지원 보드를 우선 제안한다.
- Express만 사용하는 프로젝트에서는 USB serial, IR 메시징, HID, 호스트 컴퓨터 브리지를 고려한다.

## CircuitPython 파일 관례

- 메인 프로그램은 `code.py`를 사용한다.
- 복사한 CircuitPython 라이브러리는 `lib/`에 둔다.
- 에셋은 작게 유지하고 프로젝트 안에 둔다.
- 비밀값이나 설정 가능한 값이 필요할 때만 `settings.toml`을 포함한다.
- 설치된 라이브러리 파일을 사용자가 직접 수정해야 하는 방식은 피한다.

## 실용적인 코딩 패턴

반응성 있는 입력 처리를 위해 non-blocking 루프를 사용한다.

```python
import time
from adafruit_circuitplayground import cp

last_tick = 0
interval = 0.05

while True:
    now = time.monotonic()
    if now - last_tick >= interval:
        last_tick = now
        # 입력을 읽고, 상태를 갱신하고, 출력을 렌더링한다.
```

입문자용 프로젝트에서는 프로그램 규모가 객체 구조를 정당화할 만큼 커지기 전까지 깊은 클래스 계층보다 단순한 상태 변수를 사용한다.

## 출력물 작성 기준

완성된 Circuit Playground Express 예제를 만들 때는 다음 내용을 포함한다.

- 대상 파일명. 보통 `code.py`
- `lib/`에 복사해야 하는 라이브러리. 필요한 경우에만 작성
- 장치와 상호작용하는 방법
- 임계값, 소리 크기, 조도, 가속도에 대한 보정 메모
- 예상되는 한계. 특히 메모리, 타이밍, 연결성
