//! Reusable named-hierarchy rig binding and transition playback.

use bevy::prelude::*;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimationControlSystems {
    Select,
    Bind,
    Play,
}
