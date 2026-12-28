//! Entity-targeted orbit cameras; independent of scene and screen state.

use bevy::prelude::*;

#[derive(Component)]
pub struct OrbitCamera {
    pub target: Entity,
    pub yaw: f32,
    pub distance: f32,
    pub height: f32,
    pub target_height: f32,
    pub sensitivity: f32,
    pub closeup: Option<Vec3>,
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
            closeup: None,
        }
    }

    pub(super) fn sightline(&self, position: Vec3) -> (Vec3, Vec3) {
        // Align the keyboard axes with the physical board, preserving orbit yaw.
        if let Some(center) = self.closeup {
            return (center + Vec3::new(0., 3.4, 1.55), center);
        }
        let target = position + Vec3::Y * self.target_height;
        let offset = Vec3::new(
            self.yaw.sin() * self.distance,
            self.height,
            self.yaw.cos() * self.distance,
        );
        (target + offset, target)
    }

    pub fn world_direction(&self, axis: Vec3) -> Vec3 {
        Quat::from_rotation_y(self.yaw) * axis
    }
}

/// Attach only to the camera driven by the local player's devices.
#[derive(Component)]
pub struct ControlledCamera;
