//! Reusable local character control and visual locomotion.

use crate::{camera::OrbitCamera, input::PlayerInput};
use bevy::prelude::*;
use civic_game::{MoveIntent, RunIntent};

use super::*;

pub(super) fn control(
    input: Res<PlayerInput>,
    cameras: Query<&OrbitCamera>,
    mut characters: Query<(&LocallyControlled, &mut MoveIntent, &mut RunIntent)>,
) {
    for (controller, mut intent, mut run) in &mut characters {
        intent.0 = cameras
            .get(controller.camera)
            .map_or(Vec2::ZERO, |camera| camera.world_direction(input.movement));
        run.0 = input.run;
    }
}
