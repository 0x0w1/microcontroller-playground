pub const TOTAL_PIXELS: u8 = 10;
pub const LEVEL_SCORE_STEP: u16 = 5;
pub const COUNTDOWN_STEP_START_MS: u32 = 5_000;
pub const COUNTDOWN_STEP_DECREASE_MS: u32 = 250;
pub const COUNTDOWN_STEP_MIN_MS: u32 = 500;
pub const BEEP_START_MS: u32 = 1_000;
pub const BEEP_DECREASE_MS: u32 = 100;
pub const BEEP_MIN_MS: u32 = 160;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    A,
    B,
    Combo,
}

impl Action {
    pub const fn from_index(value: u8) -> Self {
        match value % 3 {
            0 => Self::A,
            1 => Self::B,
            _ => Self::Combo,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameMode {
    Idle,
    Running,
    Success,
    Failure,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct GameState {
    pub mode: GameMode,
    pub score: u16,
    pub level: u8,
}

impl GameState {
    pub const fn new() -> Self {
        Self {
            mode: GameMode::Idle,
            score: 0,
            level: 1,
        }
    }

    pub const fn with_score(score: u16) -> Self {
        Self {
            mode: GameMode::Idle,
            score,
            level: level_for_score(score),
        }
    }

    pub const fn start_round(self) -> Self {
        Self {
            mode: GameMode::Running,
            ..self
        }
    }

    pub const fn succeed(self) -> Self {
        let score = self.score + 1;
        Self {
            mode: GameMode::Success,
            score,
            level: level_for_score(score),
        }
    }

    pub const fn fail(self) -> Self {
        Self {
            mode: GameMode::Failure,
            score: 0,
            level: 1,
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

pub const fn button_action(button_a: bool, button_b: bool) -> Option<Action> {
    match (button_a, button_b) {
        (true, true) => Some(Action::Combo),
        (true, false) => Some(Action::A),
        (false, true) => Some(Action::B),
        (false, false) => None,
    }
}

pub const fn is_correct_input(expected: Action, actual: Option<Action>) -> bool {
    match actual {
        Some(action) => action as u8 == expected as u8,
        None => false,
    }
}

pub const fn level_for_score(score: u16) -> u8 {
    1 + (score / LEVEL_SCORE_STEP) as u8
}

pub const fn countdown_step_duration_ms(level: u8) -> u32 {
    let decrease = (level.saturating_sub(1) as u32) * COUNTDOWN_STEP_DECREASE_MS;
    let duration = COUNTDOWN_STEP_START_MS.saturating_sub(decrease);
    if duration < COUNTDOWN_STEP_MIN_MS {
        COUNTDOWN_STEP_MIN_MS
    } else {
        duration
    }
}

pub const fn round_duration_ms(level: u8, total_pixels: u8) -> u32 {
    countdown_step_duration_ms(level) * total_pixels as u32
}

pub const fn beep_interval_ms(level: u8) -> u32 {
    let decrease = (level.saturating_sub(1) as u32) * BEEP_DECREASE_MS;
    let interval = BEEP_START_MS.saturating_sub(decrease);
    if interval < BEEP_MIN_MS {
        BEEP_MIN_MS
    } else {
        interval
    }
}

pub const fn countdown_pixels(elapsed_ms: u32, duration_ms: u32, total_pixels: u8) -> u8 {
    if duration_ms == 0 || elapsed_ms >= duration_ms {
        return 0;
    }
    if elapsed_ms == 0 {
        return total_pixels;
    }

    let remaining = duration_ms - elapsed_ms;
    let count = ((remaining as u64 * total_pixels as u64) / duration_ms as u64) as u8;
    if count < 1 {
        1
    } else {
        count
    }
}

pub const fn should_timeout(now_ms: u32, deadline_ms: u32) -> bool {
    now_ms >= deadline_ms
}

#[cfg(test)]
mod tests {
    use super::{
        beep_interval_ms, button_action, countdown_pixels, countdown_step_duration_ms,
        is_correct_input, level_for_score, round_duration_ms, should_timeout, Action, GameMode,
        GameState,
    };

    #[test]
    fn new_game_starts_idle_at_level_one() {
        let state = GameState::new();

        assert_eq!(state.mode, GameMode::Idle);
        assert_eq!(state.score, 0);
        assert_eq!(state.level, 1);
    }

    #[test]
    fn button_action_maps_two_buttons_to_actions() {
        assert_eq!(button_action(false, false), None);
        assert_eq!(button_action(true, false), Some(Action::A));
        assert_eq!(button_action(false, true), Some(Action::B));
        assert_eq!(button_action(true, true), Some(Action::Combo));
    }

    #[test]
    fn action_from_index_cycles_three_prompts() {
        assert_eq!(Action::from_index(0), Action::A);
        assert_eq!(Action::from_index(1), Action::B);
        assert_eq!(Action::from_index(2), Action::Combo);
        assert_eq!(Action::from_index(3), Action::A);
    }

    #[test]
    fn correct_input_requires_exact_action() {
        assert!(is_correct_input(Action::A, Some(Action::A)));
        assert!(!is_correct_input(Action::A, Some(Action::B)));
        assert!(!is_correct_input(Action::Combo, Some(Action::A)));
        assert!(!is_correct_input(Action::B, None));
    }

    #[test]
    fn level_increases_every_five_successes() {
        assert_eq!(level_for_score(0), 1);
        assert_eq!(level_for_score(4), 1);
        assert_eq!(level_for_score(5), 2);
        assert_eq!(level_for_score(12), 3);
    }

    #[test]
    fn difficulty_has_lower_bounds() {
        assert_eq!(countdown_step_duration_ms(1), 5_000);
        assert_eq!(countdown_step_duration_ms(5), 4_000);
        assert_eq!(countdown_step_duration_ms(19), 500);
        assert_eq!(countdown_step_duration_ms(30), 500);
        assert_eq!(round_duration_ms(1, 10), 50_000);
        assert_eq!(round_duration_ms(19, 10), 5_000);
        assert_eq!(beep_interval_ms(1), 1_000);
        assert_eq!(beep_interval_ms(5), 600);
        assert_eq!(beep_interval_ms(9), 200);
        assert_eq!(beep_interval_ms(10), 160);
    }

    #[test]
    fn countdown_pixels_decrease_with_elapsed_time() {
        assert_eq!(countdown_pixels(0, 2_000, 10), 10);
        assert_eq!(countdown_pixels(1_000, 2_000, 10), 5);
        assert_eq!(countdown_pixels(1_950, 2_000, 10), 1);
        assert_eq!(countdown_pixels(2_000, 2_000, 10), 0);
    }

    #[test]
    fn should_timeout_at_deadline() {
        assert!(!should_timeout(4_999, 5_000));
        assert!(should_timeout(5_000, 5_000));
    }

    #[test]
    fn success_and_failure_update_score_and_level() {
        let state = GameState::with_score(4).start_round().succeed();
        assert_eq!(state.mode, GameMode::Success);
        assert_eq!(state.score, 5);
        assert_eq!(state.level, 2);

        let failed = state.fail();
        assert_eq!(failed.mode, GameMode::Failure);
        assert_eq!(failed.score, 0);
        assert_eq!(failed.level, 1);
    }
}
