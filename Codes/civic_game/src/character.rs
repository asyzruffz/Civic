use bevy::prelude::*;

#[derive(Component)]
#[require(Position, crate::MoveIntent, crate::RunIntent, crate::Velocity)]
pub struct Character;

#[derive(Component, Default)]
pub struct Position(pub Vec2);
