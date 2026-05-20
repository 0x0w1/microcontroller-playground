import math


def tilt_strength(x, y):
    return math.sqrt((x * x) + (y * y))


def tilt_angle_degrees(x, y):
    return math.degrees(math.atan2(y, x)) % 360.0


def angle_to_led(angle_degrees, led_count=10, angle_offset_degrees=0.0):
    sector_size = 360.0 / led_count
    adjusted = (angle_degrees + angle_offset_degrees + (sector_size / 2.0)) % 360.0
    return int(adjusted // sector_size)


def select_led(
    x,
    y,
    threshold=1.4,
    led_count=10,
    angle_offset_degrees=0.0,
    previous_led=None,
    hysteresis_margin=0.0,
):
    strength = tilt_strength(x, y)
    if strength < threshold:
        if previous_led is not None and strength >= threshold - hysteresis_margin:
            return previous_led
        return None

    angle = tilt_angle_degrees(x, y)
    return angle_to_led(angle, led_count, angle_offset_degrees)
