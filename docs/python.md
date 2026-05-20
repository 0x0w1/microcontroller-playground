# MicroPython 소개

MicroPython은 마이크로컨트롤러와 임베디드 보드에서 Python 문법으로 하드웨어를 제어할 수 있도록 만든 Python 구현체입니다. 일반적인 데스크톱/서버 환경의 Python, 즉 CPython보다 훨씬 적은 메모리와 저장 공간에서 동작하도록 설계되어 LED, 버튼, 센서, 모터, 디스플레이, 무선 통신 같은 물리 장치를 직접 다루는 프로젝트에 적합합니다.

MicroPython 코드는 보통 보드 내부 플래시 저장소에 `main.py`, `boot.py` 같은 파일로 저장되고, 보드가 켜질 때 자동 실행됩니다. 개발자는 USB 시리얼 REPL이나 파일 복사 방식, 전용 IDE를 통해 코드를 올리고 바로 테스트할 수 있습니다.

## MicroPython으로 할 수 있는 일

- GPIO 핀을 사용해 LED, 버튼, 릴레이, 부저 제어
- I2C, SPI, UART 장치와 통신
- 온도, 조도, 가속도, 거리, 압력 등 센서 데이터 수집
- NeoPixel 같은 주소 지정 RGB LED 제어
- 작은 게임, 반응형 장난감, 착용형 장치, 교육용 실습 보드 제작
- Wi-Fi 또는 Bluetooth 지원 보드에서 간단한 IoT 장치 제작
- 저전력 모드와 타이머를 활용한 배터리 기반 장치 제작

## 일반 Python과의 차이 요약

여기서 "일반 Python"은 PC, 서버, 노트북에서 주로 사용하는 CPython을 의미합니다.

| 구분 | MicroPython | 일반 Python(CPython) |
| --- | --- | --- |
| 실행 환경 | 마이크로컨트롤러, 임베디드 보드 | PC, 서버, 클라우드, 라즈베리 파이 같은 고성능 Linux 보드 |
| 주요 목적 | 하드웨어 제어, 센서/액추에이터, 소형 IoT | 웹, 데이터 분석, 자동화, 서버, 데스크톱 앱, AI/ML |
| 메모리 사용 | 수십 KB에서 수 MB 환경에 맞춤 | 보통 수십 MB 이상의 메모리 사용 |
| 표준 라이브러리 | 일부만 제공, 경량화된 모듈 사용 | 매우 풍부한 표준 라이브러리 제공 |
| 외부 패키지 | 보드/포트별 제약이 큼 | `pip` 생태계가 방대함 |
| 파일 시스템 | 보드 내부 플래시 또는 외부 저장 장치 | 운영체제의 일반 파일 시스템 |
| 하드웨어 접근 | `machine`, `Pin`, `PWM`, `ADC`, `I2C`, `SPI` 등 직접 제공 | 기본 Python만으로는 직접 하드웨어 제어가 어려움 |
| 성능 | 작은 장치 기준으로 충분하지만 연산 집약 작업에는 제한적 | CPU, 메모리, OS 자원을 활용해 고성능 처리 가능 |
| 동시성 | `uasyncio`, 인터럽트, 타이머 중심 | `asyncio`, 스레드, 프로세스 등 선택지가 넓음 |
| 호환성 | Python 3 문법의 부분집합에 가까움 | Python 언어와 표준 라이브러리의 기준 구현 |

## 개발할 때 주의할 점

MicroPython은 Python과 문법이 비슷하지만 "작은 컴퓨터에서 돌아가는 Python"으로 생각해야 합니다. 메모리와 저장 공간이 제한적이므로 큰 라이브러리, 대용량 데이터, 복잡한 객체 구조를 그대로 가져오기 어렵습니다. 대신 짧고 명확한 루프, 작은 함수, 필요한 모듈만 사용하는 방식이 잘 맞습니다.

또한 보드마다 지원하는 핀, 통신 장치, 무선 기능, 저장 공간이 다릅니다. 같은 MicroPython 코드라도 ESP32, Raspberry Pi Pico, STM32, nRF 계열 보드에서 핀 이름이나 지원 기능이 달라질 수 있으므로 보드별 문서를 함께 확인하는 것이 좋습니다.

## MicroPython과 CircuitPython

CircuitPython은 MicroPython에서 파생된 Adafruit의 교육 친화적인 Python 구현체입니다. 파일을 USB 드라이브처럼 복사해서 실행하는 경험과 Adafruit 센서/보드 라이브러리 사용성이 좋습니다. 반면 MicroPython은 더 다양한 보드와 저수준 제어에 폭넓게 쓰입니다.

Adafruit Circuit Playground Express와 Circuit Playground Bluefruit는 MicroPython 자체보다는 CircuitPython을 중심으로 지원됩니다. 이 저장소에서 Circuit Playground를 다룰 때는 MicroPython 계열의 개념을 배우되, 실제 보드 코드는 CircuitPython API를 사용하게 될 가능성이 높습니다.
