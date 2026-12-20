//! Reusable named-hierarchy rig binding and transition playback.

use bevy::prelude::*;

#[derive(Component, Clone)]
pub struct AnimationRig {
    pub graph: Handle<AnimationGraph>,
    /// Named skeleton root, excluding importer-generated scene wrappers.
    pub root_name: String,
}

#[derive(Component)]
pub(super) struct BoundRig;
