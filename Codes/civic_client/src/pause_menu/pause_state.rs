//! Gameplay-wide local pause overlay.

use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct PauseMenu {
    pub(super) open: bool,
}

#[derive(Component)]
pub(super) struct PauseDialog;
