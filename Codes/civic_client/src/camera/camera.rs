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
