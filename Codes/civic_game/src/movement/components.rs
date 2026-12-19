use bevy::prelude::*;

#[derive(Component, Default)]
pub struct MoveIntent(pub Vec2);

#[derive(Component, Default)]
pub struct RunIntent(pub bool);

/// Actual velocity after world constraints, suitable for presentation and replication.
#[derive(Component, Default)]
pub struct Velocity(pub Vec2);
