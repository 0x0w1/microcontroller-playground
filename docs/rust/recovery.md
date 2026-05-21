# CircuitPython 복구 절차

Rust UF2 펌웨어를 올린 뒤 Python 프로젝트로 돌아가려면 CircuitPython UF2를 다시 플래시해야 한다.

## 백업

Rust 펌웨어를 올리기 전에 `CIRCUITPY`가 보이면 내용을 백업한다.

```bash
backup_dir="projects/cpx-backups/$(date +%Y-%m-%d-circuitpy-before-rust)"
mkdir -p "$backup_dir"
cp -R /Volumes/CIRCUITPY/. "$backup_dir/"
sync
```

## CircuitPython UF2 준비

1. Adafruit CircuitPython 다운로드 페이지에서 Circuit Playground Express용 UF2를 받는다.
2. 파일 이름 예시는 `adafruit-circuitpython-circuitplayground_express-*.uf2` 형식이다.
3. 다운로드한 UF2를 로컬에 보관한다.

## 복구 플래시

1. CPX reset 버튼을 빠르게 두 번 눌러 `CPLAYBOOT`로 진입한다.
2. `/Volumes/CPLAYBOOT`가 보이는지 확인한다.
3. CircuitPython UF2를 복사한다.

```bash
cp ~/Downloads/adafruit-circuitpython-circuitplayground_express-*.uf2 /Volumes/CPLAYBOOT/
sync
```

복사가 끝나면 보드가 재부팅되고 `CIRCUITPY` 드라이브가 다시 나타난다.

## Python 프로젝트 복원

예를 들어 폭탄 해체 게임을 복원하려면 저장소 루트에서 실행한다.

```bash
cp projects/micropython/cpx-bomb-defuse/board/code.py /Volumes/CIRCUITPY/code.py
rm -rf /Volumes/CIRCUITPY/cpx_bomb_defuse
cp -R projects/micropython/cpx-bomb-defuse/src/cpx_bomb_defuse /Volumes/CIRCUITPY/cpx_bomb_defuse
cp projects/micropython/cpx-bomb-defuse/assets/*.wav /Volumes/CIRCUITPY/
sync
```

## 확인

- `CIRCUITPY` 드라이브가 다시 보인다.
- `/Volumes/CIRCUITPY/code.py`가 존재한다.
- 보드가 CircuitPython `code.py`를 자동 실행한다.
- Rust 게임이 아니라 Python 게임 동작이 나타난다.
