use bevy::prelude::*;

/// Movement speeds in world units per second.
#[derive(Resource)]
pub struct MovementSettings {
    pub walk_speed: f32,
    pub run_speed: f32,
}

impl Default for MovementSettings {
    fn default() -> Self {
        Self {
            walk_speed: 3.5,
            run_speed: 6.0,
        }
    }
}
