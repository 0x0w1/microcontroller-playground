#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ToneCue {
    Tick,
    Success,
    Failure,
}

pub const TICK_PULSE_MS: u32 = 80;
pub const FEEDBACK_PULSE_MS: u32 = 120;

pub const fn pulse_on(elapsed_ms: u32, period_ms: u32) -> bool {
    if period_ms == 0 {
        return false;
    }
    ((elapsed_ms / period_ms) & 1) == 0
}

#[cfg(test)]
mod tests {
    use super::pulse_on;

    #[test]
    fn pulse_toggles_by_period() {
        assert!(pulse_on(0, 100));
        assert!(pulse_on(99, 100));
        assert!(!pulse_on(100, 100));
        assert!(!pulse_on(199, 100));
        assert!(pulse_on(200, 100));
    }

    #[test]
    fn zero_period_is_off() {
        assert!(!pulse_on(0, 0));
    }
}
