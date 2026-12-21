//! Presentation for authored visual keys, independent of screens and networking.

mod catalog;
mod counter;
mod proxies;
mod render;
#[cfg(test)]
mod tests;

use bevy::{camera::visibility::VisibilitySystems, prelude::*};
#[cfg(test)]
pub(super) use counter::Counter;
use proxies::{build_loading_proxies, ensure_scene_visibility};
use render::build_visuals;

pub struct SceneVisualsPlugin;

impl Plugin for SceneVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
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
