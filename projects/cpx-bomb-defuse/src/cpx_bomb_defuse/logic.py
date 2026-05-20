ACTION_A = "A"
ACTION_B = "B"
ACTION_BOTH = "AB"
ACTION_NONE = "NONE"

ACTIONS = (ACTION_A, ACTION_B, ACTION_BOTH)


def button_action(button_a, button_b):
    if button_a and button_b:
        return ACTION_BOTH
    if button_a:
        return ACTION_A
    if button_b:
        return ACTION_B
    return ACTION_NONE


def is_correct_input(expected_action, actual_action):
    return expected_action == actual_action


def action_from_random(value):
    return ACTIONS[value % len(ACTIONS)]


def level_for_score(score):
    return 1 + (score // 5)


def countdown_step_duration(level):
    duration = 5.0 - ((level - 1) * 0.25)
    if duration < 0.5:
        return 0.5
    return duration


def step_duration(level, total_pixels=10):
    return countdown_step_duration(level) * total_pixels


def beep_interval(level):
    interval = 1.0 - ((level - 1) * 0.10)
    if interval < 0.16:
        return 0.16
    return interval


def countdown_pixels(elapsed, duration, total_pixels=10):
    if elapsed >= duration:
        return 0
    if elapsed <= 0:
        return total_pixels
    remaining_ratio = (duration - elapsed) / duration
    count = int(remaining_ratio * total_pixels)
    if count < 1:
        return 1
    return count


def should_timeout(now, deadline):
    return now >= deadline
