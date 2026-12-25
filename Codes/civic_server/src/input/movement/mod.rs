mod apply;
mod receive;
mod state;
#[cfg(test)]
mod tests;

use apply::*;
use bevy::prelude::*;
use civic_game::MovementResolution;
use receive::*;
use state::MovementInputState;

pub(super) struct MovementInputPlugin;

impl Plugin for MovementInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementInputState>()
            .add_systems(Update, receive_input)
            .add_systems(FixedUpdate, apply_input.before(MovementResolution));
    }
}
