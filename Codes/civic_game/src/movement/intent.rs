use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec2);

#[derive(Component, Default)]
pub struct RunIntent(pub bool);
