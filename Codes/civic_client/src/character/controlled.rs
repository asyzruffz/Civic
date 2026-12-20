//! Reusable local character control and visual locomotion.

use bevy::prelude::*;

#[derive(Component)]
pub struct LocallyControlled {
    pub camera: Entity,
}
