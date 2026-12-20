//! Reusable local character control and visual locomotion.

use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Locomotion {
    pub(super) owner: Entity,
    pub(super) idle: bevy::animation::graph::AnimationNodeIndex,
    pub(super) walk: bevy::animation::graph::AnimationNodeIndex,
    pub(super) run: bevy::animation::graph::AnimationNodeIndex,
}
