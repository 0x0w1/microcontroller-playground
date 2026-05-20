import random
import time

try:
    from adafruit_circuitplayground import cp
except ImportError:
    from adafruit_circuitplayground.express import cpx as cp

from cpx_bomb_defuse.logic import (
    ACTION_A,
    ACTION_B,
    ACTION_NONE,
    action_from_random,
    beep_interval,
    button_action,
    countdown_pixels,
    is_correct_input,
    level_for_score,
    should_timeout,
    step_duration,
)


LED_COUNT = 10
BRIGHTNESS = 0.12
LOOP_SLEEP = 0.01
BUTTON_SETTLE = 0.05
TICK_FILES = ("tick1.wav", "tick2.wav", "tick3.wav", "tick4.wav")
BOOM_FILE = "boom.wav"

OFF = (0, 0, 0)
IDLE_COLOR = (0, 0, 16)
A_COLOR = (0, 0, 55)
B_COLOR = (55, 22, 0)
BOTH_COLOR = (35, 0, 55)
SUCCESS_COLOR = (0, 50, 8)
FAIL_COLOR = (60, 0, 0)


def sound_file_exists(file_name):
    try:
        with open(file_name, "rb"):
            return True
    except OSError:
        return False


def play_tone(frequency, duration):
    if hasattr(cp, "play_tone"):
        cp.play_tone(frequency, duration)
    else:
        cp.start_tone(frequency)
        time.sleep(duration)
        cp.stop_tone()


HAS_BOOM_FILE = sound_file_exists(BOOM_FILE)


def available_tick_files():
    files = []
    for file_name in TICK_FILES:
        if sound_file_exists(file_name):
            files.append(file_name)
    return tuple(files)


AVAILABLE_TICK_FILES = available_tick_files()


def play_file_or_tone(file_name, has_file, fallback_frequency, fallback_duration):
    if has_file:
        cp.play_file(file_name)
    else:
        play_tone(fallback_frequency, fallback_duration)


def play_tick(level):
    if AVAILABLE_TICK_FILES:
        cp.play_file(
            AVAILABLE_TICK_FILES[random.randrange(0, len(AVAILABLE_TICK_FILES))]
        )
    else:
        play_tone(330 + (level * 18), 0.025)


def play_boom():
    play_file_or_tone(BOOM_FILE, HAS_BOOM_FILE, 110, 0.28)


def clear_pixels():
    cp.pixels.fill(OFF)
    cp.pixels.show()


def fill_count(count, color):
    cp.pixels.fill(OFF)
    for index in range(count):
        cp.pixels[index] = color
    cp.pixels.show()


def prompt_color(action):
    if action == ACTION_A:
        return A_COLOR
    if action == ACTION_B:
        return B_COLOR
    return BOTH_COLOR


def show_idle():
    cp.pixels.fill(OFF)
    cp.pixels[0] = IDLE_COLOR
    cp.pixels[5] = IDLE_COLOR
    cp.pixels.show()


def wait_for_any_press():
    while not (cp.button_a or cp.button_b):
        time.sleep(LOOP_SLEEP)


def wait_for_release():
    while cp.button_a or cp.button_b:
        time.sleep(LOOP_SLEEP)


def read_stable_action():
    action = button_action(cp.button_a, cp.button_b)
    if action == ACTION_NONE:
        return ACTION_NONE
    time.sleep(BUTTON_SETTLE)
    return button_action(cp.button_a, cp.button_b)


def success_feedback(score):
    fill_count(LED_COUNT, SUCCESS_COLOR)
    play_tone(660 + (level_for_score(score) * 20), 0.06)
    play_tone(880 + (level_for_score(score) * 20), 0.06)
    clear_pixels()


def fail_feedback(score):
    fill_count(LED_COUNT, FAIL_COLOR)
    play_boom()
    clear_pixels()
    time.sleep(0.07)
    for _ in range(2):
        fill_count(LED_COUNT, FAIL_COLOR)
        time.sleep(0.08)
        clear_pixels()
        time.sleep(0.08)
    if score > 0:
        shown = score
        if shown > LED_COUNT:
            shown = LED_COUNT
        fill_count(shown, SUCCESS_COLOR)
        time.sleep(0.45)
        clear_pixels()


def choose_action():
    return action_from_random(random.randrange(0, 256))


def play_round(score):
    level = level_for_score(score)
    expected = choose_action()
    duration = step_duration(level)
    interval = beep_interval(level)
    start = time.monotonic()
    deadline = start + duration
    next_beep = start

    while True:
        now = time.monotonic()
        elapsed = now - start
        fill_count(countdown_pixels(elapsed, duration, LED_COUNT), prompt_color(expected))

        if now >= next_beep:
            play_tick(level)
            next_beep = now + interval

        actual = read_stable_action()
        if actual != ACTION_NONE:
            wait_for_release()
            return is_correct_input(expected, actual)

        if should_timeout(now, deadline):
            return False

        time.sleep(LOOP_SLEEP)


cp.pixels.brightness = BRIGHTNESS
cp.pixels.auto_write = False
clear_pixels()

score = 0

while True:
    show_idle()
    wait_for_any_press()
    wait_for_release()
    play_tone(440, 0.08)
    play_tone(660, 0.08)

    while True:
        if play_round(score):
            score += 1
            success_feedback(score)
        else:
            fail_feedback(score)
            score = 0
            break
