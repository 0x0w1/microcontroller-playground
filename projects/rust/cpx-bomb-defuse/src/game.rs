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
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::{GameMode, GameState};

    #[test]
    fn new_game_starts_idle_at_level_one() {
        let state = GameState::new();

        assert_eq!(state.mode, GameMode::Idle);
        assert_eq!(state.score, 0);
        assert_eq!(state.level, 1);
    }
}
