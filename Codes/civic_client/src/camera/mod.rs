mod control;
mod occlusion;
mod orbit;
#[cfg(test)]
mod tests;

use bevy::transform::TransformSystems;
pub(crate) use occlusion::CameraOccluder;
pub use orbit::{ControlledCamera, OrbitCamera};

use crate::input::ControlSystems;
use bevy::prelude::*;
use control::*;

pub struct OrbitCameraPlugin;

impl Plugin for OrbitCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, rotate.in_set(ControlSystems::Camera))
            .add_systems(Update, occlusion::fade_obstructions)
            .add_systems(PostUpdate, follow.before(TransformSystems::Propagate));
    }
}
