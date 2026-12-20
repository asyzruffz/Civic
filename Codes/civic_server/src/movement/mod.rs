mod publication;
#[cfg(test)]
mod tests;
mod tuning;

use bevy::prelude::*;
use publication::*;
use tuning::*;

use civic_game::MovementResolution;

pub(crate) struct ServerMovementPlugin;

impl Plugin for ServerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::console::ConsoleRegistry>();
        register_console(
            &mut app
                .world_mut()
                .resource_mut::<crate::console::ConsoleRegistry>(),
        );
        app.add_systems(FixedUpdate, publish_state.after(MovementResolution));
    }
}
