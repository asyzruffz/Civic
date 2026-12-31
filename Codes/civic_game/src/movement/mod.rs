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

use crate::{CivicPhysicsPlugin, SimulationPlugin};
use avian3d::prelude::PhysicsSystems;
use bevy::prelude::*;
use step::*;

pub struct MovementPlugin;

impl Plugin for MovementPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<CivicPhysicsPlugin>() {
            app.add_plugins(CivicPhysicsPlugin);
        }
        app.add_plugins(SimulationPlugin)
            .init_resource::<MovementSettings>()
            .add_systems(
                FixedUpdate,
                (move_characters, resolve_facing)
                    .chain()
                    .in_set(MovementResolution)
                    .after(PhysicsSystems::Last),
            );
    }
}
