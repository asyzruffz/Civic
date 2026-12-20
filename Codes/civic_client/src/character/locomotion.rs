//! Reusable local character control and visual locomotion.

use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Locomotion {
    pub(super) owner: Entity,
    pub(super) idle: AnimationNodeIndex,
    pub(super) walk: AnimationNodeIndex,
    pub(super) run: AnimationNodeIndex,
}
