mod publication;
#[cfg(test)]
mod tests;
mod tuning;

use crate::console::ConsoleRegistry;
use bevy::prelude::*;
use civic_game::MovementResolution;
use publication::*;
use tuning::*;

pub(crate) struct ServerMovementPlugin;

impl Plugin for ServerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>();
        register_console(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
        app.add_systems(FixedUpdate, publish_state.after(MovementResolution));
    }
}
