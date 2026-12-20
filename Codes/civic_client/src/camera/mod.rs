mod camera;
mod control;
mod occlusion;
#[cfg(test)]
mod tests;

pub use camera::{ControlledCamera, OrbitCamera};
pub(crate) use occlusion::CameraOccluder;

use crate::input::ControlSystems;
use bevy::prelude::*;
use control::*;

pub struct OrbitCameraPlugin;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, rotate.in_set(ControlSystems::Camera))
            .add_systems(Update, occlusion::fade_obstructions)
            .add_systems(
                PostUpdate,
                follow.before(bevy::transform::TransformSystems::Propagate),
            );
    }
}
