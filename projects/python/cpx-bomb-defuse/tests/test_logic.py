from cpx_bomb_defuse.logic import (
    ACTION_A,
    ACTION_B,
    ACTION_BOTH,
    ACTION_NONE,
    action_from_random,
    beep_interval,
    button_action,
    countdown_step_duration,
    countdown_pixels,
    is_correct_input,
    level_for_score,
    should_timeout,
    step_duration,
)


def test_button_action_maps_two_buttons_to_actions():
    assert button_action(False, False) == ACTION_NONE
    assert button_action(True, False) == ACTION_A
    assert button_action(False, True) == ACTION_B
    assert button_action(True, True) == ACTION_BOTH


def test_is_correct_input_requires_exact_action():
    assert is_correct_input(ACTION_A, ACTION_A)
    assert not is_correct_input(ACTION_A, ACTION_B)
    assert not is_correct_input(ACTION_BOTH, ACTION_A)


def test_action_from_random_cycles_three_prompts():
    assert action_from_random(0) == ACTION_A
    assert action_from_random(1) == ACTION_B
    assert action_from_random(2) == ACTION_BOTH
    assert action_from_random(3) == ACTION_A


def test_level_increases_every_five_successes():
    assert level_for_score(0) == 1
    assert level_for_score(4) == 1
    assert level_for_score(5) == 2
    assert level_for_score(12) == 3


def test_difficulty_has_lower_bounds():
    assert countdown_step_duration(1) == 5.0
    assert countdown_step_duration(5) == 4.0
    assert countdown_step_duration(19) == 0.5
    assert countdown_step_duration(30) == 0.5
    assert step_duration(1) == 50.0
    assert step_duration(19) == 5.0
    assert beep_interval(1) == 1.0
    assert round(beep_interval(5), 2) == 0.6
    assert round(beep_interval(9), 2) == 0.2
    assert beep_interval(10) == 0.16


def test_countdown_pixels_decrease_with_elapsed_time():
    assert countdown_pixels(0.0, 2.0) == 10
    assert countdown_pixels(1.0, 2.0) == 5
    assert countdown_pixels(1.95, 2.0) == 1
    assert countdown_pixels(2.0, 2.0) == 0


def test_should_timeout_at_deadline():
    assert not should_timeout(4.99, 5.0)
    assert should_timeout(5.0, 5.0)
