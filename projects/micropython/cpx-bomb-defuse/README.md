# CPX 폭탄 해체 게임

Circuit Playground Express만으로 실행하는 버튼 반응 게임이다. NeoPixel 링은 남은 시간을 표시하고, 소리는 긴장감과 성공/실패 피드백을 담당한다.

## 게임 규칙

1. 보드가 대기 상태일 때 A 또는 B 버튼을 누르면 게임이 시작된다.
2. LED 색에 맞는 버튼을 제한 시간 안에 누른다.
3. 성공할 때마다 점수가 오르고, 5점마다 난이도가 올라간다.
4. 제한 시간이 지나거나 틀린 버튼을 누르면 실패한다.
5. 실패 후 초록 LED 개수로 이번 점수를 짧게 보여준 뒤 대기 상태로 돌아간다.

## 입력 색상

- 파랑: A 버튼
- 주황: B 버튼
- 보라: A+B 동시 입력

## 보드 동작

- 대기 상태에서는 파란 LED 하나가 0.5초마다 한 칸씩 이동한다.
- LED 링 개수는 남은 시간을 뜻한다.
- 시간이 줄어들수록 켜진 LED 개수가 줄어든다.
- 레벨 1에서는 5초마다 LED가 한 칸씩 줄어든다.
- 레벨이 오를 때마다 LED 한 칸당 시간이 0.25초씩 짧아진다.
- 최대 난이도에서는 0.5초마다 LED가 한 칸씩 줄어든다.
- `tick1.wav`부터 `tick4.wav`가 있으면 타이머 소리로 랜덤 반복 재생하고, 없으면 짧은 톤을 낸다.
- 째깍 소리는 레벨 1에서 1.0초마다 나고, 레벨이 오를 때마다 0.10초씩 빨라진다.
- 째깍 간격은 최소 0.16초까지 줄어든다.
- 성공하면 짧은 상승음과 초록 LED가 나온다.
- 실패하면 `boom.wav`가 있으면 폭발음으로 재생하고, 없으면 낮은 톤과 빨간 LED가 나온다.

## 사운드 파일

선택 사운드 파일은 CPX 루트에 둔다.

```text
/Volumes/CIRCUITPY/
├── code.py
├── tick1.wav
├── tick2.wav
├── tick3.wav
├── tick4.wav
├── boom.wav
└── cpx_bomb_defuse/
```

- `tick1.wav`-`tick4.wav`: 째깍 소리. 코드가 매번 랜덤으로 하나를 골라 재생한다.
- `boom.wav`: 실패 폭발음. 현재 프로젝트 자산은 `dynamite_with_sensor.wav`를 CPX용 WAV로 변환한 파일이다.

WAV 파일은 CPX에서 재생 가능한 작은 mono PCM WAV로 준비한다. 권장 변환 예시는 아래와 같다.

```bash
ffmpeg -i input.mp3 -ac 1 -ar 16000 -sample_fmt s16 tick1.wav
ffmpeg -i input.mp3 -ac 1 -ar 16000 -sample_fmt s16 boom.wav
```

파일이 없으면 게임은 자동으로 내장 톤 fallback을 사용한다.

이 저장소에는 CPX용으로 변환한 WAV 파일이 `assets/`에 포함되어 있다.

```text
projects/micropython/cpx-bomb-defuse/assets/
├── boom.wav
├── tick1.wav
├── tick2.wav
├── tick3.wav
└── tick4.wav
```

## 호스트 테스트

```bash
cd projects/micropython/cpx-bomb-defuse
uv sync --dev
uv run pytest
uv run ruff check .
```

테스트는 버튼 입력 판정, 난이도 계산, 카운트다운 LED 개수 같은 순수 로직만 확인한다. 실제 버튼 반응, 소리, NeoPixel 밝기와 타이밍은 CPX에서 확인해야 한다.

## CPX에 복사하기

macOS에서 CPX가 `/Volumes/CIRCUITPY`로 마운트되어 있을 때 저장소 루트에서 실행한다.

```bash
cp projects/micropython/cpx-bomb-defuse/board/code.py /Volumes/CIRCUITPY/code.py
rm -rf /Volumes/CIRCUITPY/cpx_bomb_defuse
cp -R projects/micropython/cpx-bomb-defuse/src/cpx_bomb_defuse /Volumes/CIRCUITPY/cpx_bomb_defuse
cp projects/micropython/cpx-bomb-defuse/assets/*.wav /Volumes/CIRCUITPY/
sync
```

최종 파일 구조는 아래와 같다.

```text
/Volumes/CIRCUITPY/
├── code.py
├── tick1.wav
├── tick2.wav
├── tick3.wav
├── tick4.wav
├── boom.wav
└── cpx_bomb_defuse/
    ├── __init__.py
    └── logic.py
```

## 조정 포인트

`board/code.py` 상단에서 밝기와 타이밍을 조정할 수 있다.

```python
BRIGHTNESS = 0.18
COMBO_WINDOW = 0.03
IDLE_STEP_INTERVAL = 0.5
```

동시 입력이 너무 어렵게 느껴지면 `COMBO_WINDOW`를 조금 늘린다.
