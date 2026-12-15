//! Reusable named-hierarchy rig binding and transition playback.
mod binding;
mod playback;
#[cfg(test)]
mod tests;

use bevy::{animation::graph::AnimationNodeIndex, prelude::*};
use std::time::Duration;

pub struct AnimationPlaybackPlugin;

#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimationControlSystems {
    Select,
    Bind,
    Play,
}

#[derive(Component, Clone)]
pub struct AnimationRig {
    pub graph: Handle<AnimationGraph>,
    /// Named skeleton root, excluding importer-generated scene wrappers.
    pub root_name: String,
}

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

#[derive(Component)]
struct BoundRig;

#[derive(Component)]
struct Playing(AnimationRequest);

impl Plugin for AnimationPlaybackPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                AnimationControlSystems::Select,
                AnimationControlSystems::Bind,
                AnimationControlSystems::Play,
            )
                .chain(),
        )
        .add_systems(
            Update,
            binding::bind_rigs.in_set(AnimationControlSystems::Bind),
        )
        .add_systems(
            Update,
            playback::play_requests.in_set(AnimationControlSystems::Play),
        );
    }
}
