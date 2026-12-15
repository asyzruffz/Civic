use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Screen {
    #[default]
    Title,
    Loading,
    Sandbox,
}
