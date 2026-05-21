use crate::game::Action;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonAction {
    None,
    A,
    B,
    Combo,
}

impl From<Option<Action>> for ButtonAction {
    fn from(action: Option<Action>) -> Self {
        match action {
            Some(Action::A) => Self::A,
            Some(Action::B) => Self::B,
            Some(Action::Combo) => Self::Combo,
            None => Self::None,
        }
    }
}
