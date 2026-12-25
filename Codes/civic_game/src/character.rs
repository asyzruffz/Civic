use crate::{MoveIntent, RunIntent, Velocity};
use bevy::prelude::*;

#[derive(Component)]
#[require(Position, MoveIntent, RunIntent, Velocity, Facing)]
pub struct Character;

#[derive(Component, Default)]
pub struct Position(pub Vec3);

/// Authoritative horizontal direction in which the character is facing.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Facing(pub Vec3);

impl Default for Facing {
    fn default() -> Self {
        Self(Vec3::Z)
    }
}
