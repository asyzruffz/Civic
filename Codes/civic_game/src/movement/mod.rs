mod collision;
mod intent;
mod movement;
mod resolution;
mod settings;
#[cfg(test)]
mod tests;
mod velocity;

pub use intent::{MoveIntent, RunIntent};
pub use resolution::MovementResolution;
pub use settings::MovementSettings;
pub use velocity::Velocity;

use crate::SimulationPlugin;
use bevy::prelude::*;
use collision::*;
use movement::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(SimulationPlugin)
            .init_resource::<MovementSettings>()
            .add_systems(FixedUpdate, move_characters.in_set(MovementResolution));
    }
}
