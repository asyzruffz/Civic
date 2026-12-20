use bevy::prelude::*;

/// Actual velocity after world constraints, suitable for presentation and replication.
#[derive(Component, Default)]
pub struct Velocity(pub Vec2);
