//! Reusable named-hierarchy rig binding and transition playback.

use bevy::{animation::graph::AnimationNodeIndex, prelude::*};
use std::time::Duration;

#[derive(Component, Clone, Copy, PartialEq)]
pub struct AnimationRequest {
    pub node: AnimationNodeIndex,
    pub repeating: bool,
    pub fade: Duration,
    pub speed: f32,
}

impl AnimationRequest {
    pub fn looping(node: AnimationNodeIndex) -> Self {
        Self {
            node,
            repeating: true,
            fade: Duration::from_millis(180),
            speed: 1.0,
        }
    }
}
