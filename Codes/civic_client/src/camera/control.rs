//! Entity-targeted orbit cameras; independent of scene and screen state.

use crate::input::PlayerInput;
use bevy::prelude::*;
use civic_game::{Position, Terrain};

use super::*;

pub(super) fn rotate(
    input: Res<PlayerInput>,
    mut cameras: Query<&mut OrbitCamera, With<ControlledCamera>>,
) {
    for mut camera in &mut cameras {
        camera.yaw =
            (camera.yaw + input.orbit_delta * camera.sensitivity).rem_euclid(std::f32::consts::TAU);
    }
}

pub(super) fn follow(
    terrain: Res<Terrain>,
    targets: Query<&Position>,
    mut cameras: Query<(&OrbitCamera, &mut Transform)>,
) {
    for (camera, mut transform) in &mut cameras {
        let Ok(position) = targets.get(camera.target) else {
            continue;
        };
        let target = Vec3::new(
            position.0.x,
            terrain.height_at(position.0) + camera.target_height,
            position.0.y,
        );
        let offset = Vec3::new(
            camera.yaw.sin() * camera.distance,
            camera.height,
            camera.yaw.cos() * camera.distance,
        );
        *transform = Transform::from_translation(target + offset).looking_at(target, Vec3::Y);
    }
}
