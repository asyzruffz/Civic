//! Entity-targeted orbit cameras; independent of scene and screen state.

use super::{ControlledCamera, OrbitCamera};
use crate::input::PlayerInput;
use bevy::prelude::*;
use civic_game::Position;
use std::f32::consts::TAU;

pub(super) fn rotate(
    input: Res<PlayerInput>,
    mut cameras: Query<&mut OrbitCamera, With<ControlledCamera>>,
) {
    for mut camera in &mut cameras {
        camera.yaw = (camera.yaw + input.orbit_delta * camera.sensitivity).rem_euclid(TAU);
    }
}

pub(super) fn follow(
    targets: Query<&Position>,
    mut cameras: Query<(&OrbitCamera, &mut Transform)>,
) {
    for (camera, mut transform) in &mut cameras {
        let Ok(position) = targets.get(camera.target) else {
            continue;
        };
        let (origin, target) = camera.sightline(position.0);
        *transform = Transform::from_translation(origin).looking_at(target, Vec3::Y);
    }
}
