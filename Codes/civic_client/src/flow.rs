use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Screen {
    #[default]
    Title,
    Loading,
    Gameplay,
}

impl Screen {
    pub(crate) fn is_gameplay(self) -> bool {
        self == Self::Gameplay
    }
}
