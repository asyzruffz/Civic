use bevy::prelude::*;

/// The same area definition drives movement limits and client scenery.
#[derive(Resource)]
pub struct PlayableArea {
    pub half_size: Vec2,
    pub clearance_radius: f32,
}

impl Default for PlayableArea {
    fn default() -> Self {
        Self {
            half_size: Vec2::splat(10.0),
            // Includes the resident's outstretched arms and boundary-wall clearance.
            clearance_radius: 0.85,
        }
    }
}
