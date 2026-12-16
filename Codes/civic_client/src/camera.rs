//! Entity-targeted orbit cameras; independent of scene and screen state.
#[cfg(test)]
#[path = "tests/camera.rs"]
mod tests;
use crate::input::{ControlSystems, PlayerInput};
use bevy::prelude::*;
use civic_game::{Position, Terrain};

mod occlusion;
pub(crate) use occlusion::CameraOccluder;

pub struct OrbitCameraPlugin;

#[derive(Component)]
pub struct OrbitCamera {
    pub target: Entity,
    pub yaw: f32,
    pub distance: f32,
    pub height: f32,
    pub target_height: f32,
    pub sensitivity: f32,
}

impl OrbitCamera {
    pub fn new(target: Entity) -> Self {
        Self {
            target,
            yaw: 0.0,
            distance: 12.0,
            height: 16.0,
            target_height: 0.8,
            sensitivity: 0.006,
        }
    }

    pub fn world_direction(&self, axis: Vec2) -> Vec2 {
        let (sin, cos) = self.yaw.sin_cos();
        Vec2::new(cos * axis.x + sin * axis.y, -sin * axis.x + cos * axis.y)
    }
}

/// Attach only to the camera driven by the local player's devices.
#[derive(Component)]
pub struct ControlledCamera;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, rotate.in_set(ControlSystems::Camera))
            .add_systems(Update, occlusion::hide_obstructions)
            .add_systems(
                PostUpdate,
                follow.before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

fn rotate(input: Res<PlayerInput>, mut cameras: Query<&mut OrbitCamera, With<ControlledCamera>>) {
    for mut camera in &mut cameras {
        camera.yaw =
            (camera.yaw + input.orbit_delta * camera.sensitivity).rem_euclid(std::f32::consts::TAU);
    }
}

fn follow(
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
