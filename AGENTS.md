# 저장소 규칙

- 사용자가 다르게 요청하지 않으면 저장소 문서와 사용자-facing 설명은 한국어로 작성한다.
- 이 저장소에서 MicroPython, CircuitPython, Circuit Playground Express, 임베디드 게임, 장난감, 센서 로깅, IoT 실험, 하드웨어 예제 작업을 할 때는 `$micropython-playground`를 사용한다.
- Circuit Playground Express는 CircuitPython 우선으로 다룬다. 입문자 친화적인 Express 프로젝트에서는 `code.py`와 `adafruit_circuitplayground` API를 우선한다.
- Circuit Playground Express에 BLE나 Wi-Fi가 있다고 가정하지 않는다. BLE가 필요하면 Circuit Playground Bluefruit를, Wi-Fi가 필요하면 네트워크 지원 보드를 권장한다.
- 보드 코드는 작고 메모리를 의식해서 작성한다. CPython 전용 패키지, 큰 의존성, OS별 가정, 긴 blocking 루프, 무제한으로 증가하는 데이터를 피한다.
- 가능한 경우 호스트에서 테스트할 수 있는 로직과 하드웨어 접근 코드를 분리한다.
- 연결된 장치와 원하는 작업을 확인하지 않은 상태에서는 펌웨어 플래시, 마운트된 보드로 파일 복사, 시리얼 연결을 수행하지 않는다.
