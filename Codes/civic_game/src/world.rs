use bevy::prelude::*;

/// The same area definition drives movement limits and client scenery.
#[derive(Resource)]
pub struct WalkingArea {
    pub half_size: Vec2,
    pub character_radius: f32,
}

impl Default for WalkingArea {
    fn default() -> Self {
        Self {
            half_size: Vec2::splat(10.0),
            // Includes the resident's outstretched arms and boundary-wall clearance.
            character_radius: 0.85,
        }
    }
}
