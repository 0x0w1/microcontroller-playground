# Adafruit Circuit Playground 모델 비교

Adafruit Circuit Playground는 둥근 형태의 교육용 마이크로컨트롤러 보드 제품군입니다. 보드 가장자리에 악어 클립으로 연결하기 쉬운 패드가 있고, LED, 버튼, 센서, 스피커가 기본으로 들어 있어 납땜 없이 물리 컴퓨팅 프로젝트를 빠르게 만들 수 있습니다.

대표 모델은 Circuit Playground Classic, Circuit Playground Express, Circuit Playground Bluefruit입니다. 키트나 한정판 패키지는 보드 구성이 거의 같으므로, 이 문서에서는 하드웨어 세대가 다른 세 모델을 기준으로 비교합니다.

## 모델별 차이 요약

| 모델 | 주 칩 | 성능 | 프로그래밍 환경 | 무선 | 저장 공간 | 적합한 개발 |
| --- | --- | --- | --- | --- | --- | --- |
| Circuit Playground Classic | ATmega32u4 | 8비트 AVR, 3.3V, 8MHz | Arduino IDE, Code.org | 없음 | 매우 제한적 | Arduino 기반 기초 전자 실습, USB HID, 간단한 센서/LED 프로젝트 |
| Circuit Playground Express | ATSAMD21G18 | ARM Cortex-M0+, 3.3V, 48MHz | MakeCode, CircuitPython, Arduino, Code.org | 적외선 송수신 | 2MB SPI Flash | CircuitPython 학습, MakeCode 블록 코딩, 센서 기반 게임/장치 |
| Circuit Playground Bluefruit | nRF52840 | ARM Cortex-M4F 계열, BLE 지원, Express보다 강력 | CircuitPython, Arduino, 제한적 MakeCode Maker | Bluetooth Low Energy | 2MB SPI Flash | BLE 리모컨, 모바일 앱 연동, 무선 센서, 웨어러블 프로젝트 |

## 공통 특징

- 둥근 보드 형태와 악어 클립 친화적 입출력 패드
- 10개의 mini NeoPixel RGB LED
- A/B 버튼과 슬라이드 스위치
- 온도, 조도, 가속도, 소리 입력 등 교육용 프로젝트에 자주 쓰이는 센서
- USB를 통한 프로그래밍, 시리얼 통신, HID 입력 장치 프로젝트 가능
- 배터리 팩을 연결해 휴대용 프로젝트로 확장 가능

## Circuit Playground Classic

Circuit Playground Classic은 가장 초기 모델입니다. ATmega32u4 마이크로컨트롤러를 사용하며 3.3V, 8MHz로 동작합니다. Arduino Leonardo 계열과 비슷한 성격의 8비트 AVR 보드라고 보면 됩니다.

### 탑재 칩과 장치

- 주 칩: ATmega32u4
- 모션 센서: LIS3DH 3축 가속도 센서
- 온도 센서: 서미스터
- 조도 센서: 포토트랜지스터
- 소리 센서: MEMS 마이크
- 출력 장치: 10개 mini NeoPixel, 미니 스피커/버저, 빨간 기본 LED
- 입력 장치: A/B 버튼, 슬라이드 스위치
- 연결: 8개 악어 클립 친화 입출력 패드, I2C, UART, 아날로그 입력, PWM 출력 일부 지원
- USB: 프로그래밍, 시리얼, 키보드/마우스/조이스틱/MIDI 같은 USB HID 프로젝트 가능

### 개발할 수 있는 기능

- 버튼을 누르면 NeoPixel 색상이 바뀌는 반응형 장난감
- 기울기나 흔들림을 감지하는 주사위, 게임 컨트롤러, 알람
- 조도나 온도에 반응하는 간단한 환경 센서
- USB 키보드, 마우스, MIDI 입력 장치
- Arduino 수업용 디지털/아날로그 입출력 실습

### 성능과 한계

Classic은 Circuit Playground 제품군 중 성능과 메모리 여유가 가장 작습니다. Arduino C/C++ 기반의 짧고 직접적인 하드웨어 제어에는 적합하지만, CircuitPython이나 MakeCode는 지원하지 않습니다. Python 계열 학습이나 파일 기반 스크립트 실행을 목표로 한다면 Express 이상 모델이 더 적합합니다.

## Circuit Playground Express

Circuit Playground Express는 Classic의 후속 모델로, 교육용 보드로 가장 범용성이 좋습니다. ATSAMD21G18 ARM Cortex-M0+ 칩을 사용하며 48MHz로 동작합니다. Classic보다 처리 성능이 높고, CircuitPython과 MakeCode를 지원하기 때문에 블록 코딩에서 Python 계열 코드까지 자연스럽게 넘어갈 수 있습니다.

### 탑재 칩과 장치

- 주 칩: ATSAMD21G18 ARM Cortex-M0+
- 저장 장치: 2MB SPI Flash
- 모션 센서: LIS3DH 3축 가속도 센서
- 온도 센서: 서미스터
- 조도 센서: 포토트랜지스터
- 소리 센서: MEMS 마이크
- 적외선: IR 수신/송신, 근접 센서처럼 활용 가능
- 출력 장치: 10개 mini NeoPixel, 미니 스피커, 빨간 기본 LED
- 입력 장치: A/B 버튼, 슬라이드 스위치, 정전식 터치 입력 패드
- 연결: 8개 악어 클립 친화 입출력 패드, I2C, UART, 아날로그 입력, PWM, 일부 아날로그 출력
- USB: 프로그래밍, 시리얼, 키보드/마우스/조이스틱/MIDI 같은 USB HID 프로젝트 가능

### 개발할 수 있는 기능

- CircuitPython으로 만드는 미니 게임, 반응형 조명, 사운드 장치
- MakeCode 블록 기반 교육용 프로젝트
- 적외선 리모컨 송수신, 보드 간 IR 메시지 전송
- 터치 패드를 활용한 악기, 게임 입력 장치, 퍼즐
- 가속도 센서를 이용한 만보기, 흔들기 입력, 방향 감지 장치
- 조도/온도/소리 센서를 조합한 환경 반응형 작품

### 성능과 한계

Express는 Classic보다 훨씬 여유가 있으며, 2MB SPI Flash 덕분에 CircuitPython 코드와 라이브러리를 보드에 저장해 실행할 수 있습니다. 다만 Cortex-M0+급 보드이므로 큰 이미지 처리, 복잡한 오디오 처리, 대용량 네트워킹 같은 작업에는 맞지 않습니다. 무선 통신이 필요하다면 Bluefruit가 더 적합합니다.

## Circuit Playground Bluefruit

Circuit Playground Bluefruit는 Circuit Playground 제품군의 BLE 지원 모델입니다. nRF52840 칩을 사용해 Express보다 강력한 처리 성능과 Bluetooth Low Energy 연결 기능을 제공합니다. 모바일 앱, 다른 BLE 장치, 무선 센서 네트워크와 연동하는 프로젝트에 적합합니다.

### 탑재 칩과 장치

- 주 칩: nRF52840 ARM Cortex-M4 계열, Bluetooth Low Energy 지원
- 저장 장치: 2MB SPI Flash
- 모션 센서: LIS3DH 3축 가속도 센서
- 온도 센서: 서미스터
- 조도 센서: 포토트랜지스터, 색상/맥박 센서처럼 응용 가능
- 소리 센서: MEMS 마이크
- 출력 장치: 10개 mini NeoPixel, Class-D 앰프가 있는 7.5mm 미니 스피커/버저, 빨간 기본 LED
- 입력 장치: A/B 버튼, 슬라이드 스위치
- 연결: 8개 악어 클립 친화 입출력 패드, I2C, UART, 아날로그 입력 6개, PWM 출력
- USB: 프로그래밍, 시리얼, 키보드/마우스/조이스틱/MIDI 같은 USB HID 프로젝트 가능

### 개발할 수 있는 기능

- 스마트폰 앱과 연동되는 BLE 조명 컨트롤러
- 무선 버튼, BLE 리모컨, 간단한 게임 컨트롤러
- 센서 값을 BLE로 전송하는 휴대용 데이터 로거
- 웨어러블 조명, 코스튬, 소품 제어 장치
- BLE MIDI 또는 무선 입력 장치 실험
- CircuitPython으로 작성하는 무선 센서/액추에이터 프로젝트

### 성능과 한계

Bluefruit는 세 모델 중 가장 강력한 축에 속하며, BLE가 기본으로 필요한 프로젝트에서는 사실상 첫 선택지입니다. 다만 일반 Circuit Playground Express용 MakeCode 경험과 완전히 같지는 않습니다. Adafruit 문서 기준으로 Bluefruit는 CircuitPython과 Arduino 중심으로 사용하는 것이 안정적이며, MakeCode Maker는 제한적이거나 실험적인 선택지로 보는 것이 좋습니다.

## 어떤 모델을 선택할까?

- Arduino 기초와 저렴한 입출력 실습이 목적이면 Classic
- Python 계열 학습, MakeCode, 센서/LED/소리 프로젝트를 폭넓게 해보고 싶으면 Express
- Bluetooth Low Energy와 모바일 앱 연동이 필요하면 Bluefruit

처음 시작하는 학습자에게는 Express가 가장 균형 잡힌 선택입니다. MicroPython 계열 문법을 익히며 실제 보드에서 Python 스타일 코드를 실행하려면 CircuitPython을 지원하는 Express 또는 Bluefruit를 선택하는 것이 좋습니다.

## 참고 자료

- [Adafruit Learning System: Circuit Playground Classic 가이드](https://learn.adafruit.com/introducing-circuit-playground/overview)
- [Adafruit Learning System: Circuit Playground Express 가이드](https://learn.adafruit.com/adafruit-circuit-playground-express)
- [Adafruit Learning System: Circuit Playground Bluefruit 가이드](https://learn.adafruit.com/adafruit-circuit-playground-bluefruit/overview)
- [Adafruit Circuit Playground 제품 카테고리](https://www.adafruit.com/circuitplayground)
