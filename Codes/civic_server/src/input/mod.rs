//! Network input adapters for authoritative simulation.

mod movement;

use bevy::prelude::*;

pub(crate) struct ServerInputPlugin;

impl Plugin for ServerInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(movement::MovementInputPlugin);
    }
}
