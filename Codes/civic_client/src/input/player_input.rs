use bevy::prelude::*;

#[derive(Resource, Default)]
pub struct PlayerInput {
    pub movement: Vec2,
    pub orbit_delta: f32,
    pub run: bool,
}
