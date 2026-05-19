import time

try:
    from adafruit_circuitplayground import cp
except ImportError:
    from adafruit_circuitplayground.express import cpx as cp
from tilt_ground_led.logic import select_led


LED_COUNT = 10
UPDATE_INTERVAL = 0.05
TILT_THRESHOLD = 1.4
HYSTERESIS_MARGIN = 0.35
BRIGHTNESS = 0.12
ACTIVE_COLOR = (0, 40, 0)

# 실제 LED 번호와 책상 위 방향이 다르면 이 값들을 보정한다.
ANGLE_OFFSET_DEGREES = -90.0
X_SIGN = 1
Y_SIGN = 1


def show_led(index):
    cp.pixels.fill((0, 0, 0))
    if index is not None:
        cp.pixels[index] = ACTIVE_COLOR
    cp.pixels.show()


cp.pixels.brightness = BRIGHTNESS
cp.pixels.auto_write = False
show_led(None)

previous_led = None
last_update = 0.0

while True:
    now = time.monotonic()
    if now - last_update >= UPDATE_INTERVAL:
        last_update = now
        x, y, _z = cp.acceleration
        previous_led = select_led(
            x * X_SIGN,
            y * Y_SIGN,
            threshold=TILT_THRESHOLD,
            led_count=LED_COUNT,
            angle_offset_degrees=ANGLE_OFFSET_DEGREES,
            previous_led=previous_led,
            hysteresis_margin=HYSTERESIS_MARGIN,
        )
        show_led(previous_led)

    time.sleep(0.005)
