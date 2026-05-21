from tilt_ground_led.logic import (
    angle_to_led,
    select_led,
    tilt_angle_degrees,
    tilt_strength,
)


def test_tilt_strength_uses_xy_plane_only():
    assert tilt_strength(3.0, 4.0) == 5.0


def test_tilt_angle_degrees_returns_compass_like_degrees():
    assert tilt_angle_degrees(1.0, 0.0) == 0.0
    assert tilt_angle_degrees(0.0, 1.0) == 90.0
    assert tilt_angle_degrees(-1.0, 0.0) == 180.0
    assert tilt_angle_degrees(0.0, -1.0) == 270.0


def test_angle_to_led_rounds_to_nearest_sector():
    assert angle_to_led(0.0, led_count=10) == 0
    assert angle_to_led(17.9, led_count=10) == 0
    assert angle_to_led(18.0, led_count=10) == 1
    assert angle_to_led(90.0, led_count=10) == 3
    assert angle_to_led(350.0, led_count=10) == 0


def test_angle_to_led_allows_physical_offset_calibration():
    assert angle_to_led(0.0, led_count=10, angle_offset_degrees=36.0) == 1
    assert angle_to_led(350.0, led_count=10, angle_offset_degrees=36.0) == 1


def test_select_led_returns_none_inside_dead_zone():
    assert select_led(0.2, 0.2, threshold=1.4) is None


def test_select_led_keeps_previous_led_inside_hysteresis_band():
    assert (
        select_led(
            1.1,
            0.0,
            threshold=1.4,
            previous_led=4,
            hysteresis_margin=0.35,
        )
        == 4
    )


def test_select_led_drops_previous_led_below_hysteresis_band():
    assert (
        select_led(
            1.0,
            0.0,
            threshold=1.4,
            previous_led=4,
            hysteresis_margin=0.35,
        )
        is None
    )


def test_select_led_maps_xy_tilt_to_led_index():
    assert select_led(3.0, 0.0, threshold=1.4) == 0
    assert select_led(0.0, 3.0, threshold=1.4) == 3
    assert select_led(-3.0, 0.0, threshold=1.4) == 5
    assert select_led(0.0, -3.0, threshold=1.4) == 8
