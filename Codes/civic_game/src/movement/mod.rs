mod collision;
mod intent;
mod resolution;
mod settings;
mod step;
#[cfg(test)]
mod tests;
mod velocity;

pub use intent::{MoveIntent, RunIntent};
pub use resolution::MovementResolution;
pub use settings::MovementSettings;
pub use velocity::Velocity;

use crate::SimulationPlugin;
use bevy::prelude::*;
pub(crate) use collision::BODY_HEIGHT;
use collision::move_with_obstacles;
use step::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SimulationPlugin)
            .init_resource::<MovementSettings>()
            .add_systems(
                FixedUpdate,
                (move_characters, resolve_facing)
                    .chain()
                    .in_set(MovementResolution),
            );
    }
}
