use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec3);

#[derive(Component, Default)]
pub struct RunIntent(pub bool);
