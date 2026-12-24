//! Reusable named-hierarchy rig binding and transition playback.

use super::*;
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct Playing(pub(super) AnimationRequest);
