//! Reusable named-hierarchy rig binding and transition playback.

use bevy::prelude::*;

use super::*;

#[derive(Component)]
pub(super) struct Playing(pub(super) AnimationRequest);
