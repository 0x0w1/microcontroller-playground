# 사운드 자산

이 폴더의 WAV 파일은 Circuit Playground Express에서 재생하기 쉽도록 `mono 16000 Hz 16-bit PCM WAV`로 변환한 파일이다.

- `tick1.wav`-`tick4.wav`: `/Users/houston/Downloads/ticks/ticking clock - tick*.wav`에서 변환
- `boom.wav`: `/Users/houston/Downloads/dynamite_with_sensor.wav`에서 변환

변환에는 macOS `afconvert`를 사용했다.

```bash
afconvert -f WAVE -d LEI16@16000 -c 1 input.wav output.wav
```
