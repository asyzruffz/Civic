use crate::{MoveIntent, RunIntent, Velocity};
use bevy::prelude::*;

#[derive(Component)]
#[require(Position, MoveIntent, RunIntent, Velocity)]
pub struct Character;

#[derive(Component, Default)]
pub struct Position(pub Vec3);
