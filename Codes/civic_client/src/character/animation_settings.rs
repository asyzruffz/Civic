//! Reusable local character control and visual locomotion.

use bevy::prelude::*;

/// World speed represented by each locomotion clip at playback rate 1.
#[derive(Resource)]
pub struct AnimationSpeedSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSpeedSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}
