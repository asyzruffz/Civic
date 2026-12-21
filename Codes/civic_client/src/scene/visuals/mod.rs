//! Presentation for authored visual keys, independent of screens and networking.

mod catalog;
mod proxies;
mod render;
#[cfg(test)]
mod tests;

use bevy::{camera::visibility::VisibilitySystems, prelude::*};
use proxies::{build_loading_proxies, ensure_scene_visibility};
use render::build_visuals;

#[derive(Resource)]
pub(crate) struct SceneVisualsEnabled;

pub struct SceneVisualsPlugin;

impl Plugin for SceneVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SceneVisualsEnabled).add_systems(
            PostUpdate,
            (
                ensure_scene_visibility,
                build_visuals,
                build_loading_proxies,
            )
                .chain()
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}
