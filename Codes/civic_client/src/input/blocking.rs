use bevy::prelude::*;
use std::collections::HashSet;

/// An overlay that prevents local gameplay input.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InputBlocker {
    PauseMenu,
    Console,
    Settings,
    Dialogue,
    Career,
}

/// Active reasons for blocking local gameplay input.
#[derive(Resource, Default)]
pub struct GameplayInputBlocked {
    reasons: HashSet<InputBlocker>,
}

impl GameplayInputBlocked {
    pub fn set(&mut self, reason: InputBlocker, active: bool) {
        if active {
            self.reasons.insert(reason);
        } else {
            self.reasons.remove(&reason);
        }
    }

    pub fn contains(&self, reason: InputBlocker) -> bool {
        self.reasons.contains(&reason)
    }

    pub fn is_blocked(&self) -> bool {
        !self.reasons.is_empty()
    }
}
