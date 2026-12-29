use bevy::prelude::*;
use civic_game::GameData;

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

pub(crate) fn destination(data: &GameData) -> String {
    let mut world = data
        .rules
        .location
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .replace(['-', '_'], " ");
    if let Some(initial) = world.get_mut(..1) {
        initial.make_ascii_uppercase();
    }
    world
}
