//! Presentation for authored visual keys, independent of screens and networking.

mod catalog;
mod proxies;
mod readiness;
mod render;
#[cfg(test)]
mod tests;

use bevy::{camera::visibility::VisibilitySystems, prelude::*};
pub use catalog::VisualCatalog;
use civic_game::AssetRoot;
pub(crate) use proxies::LoadingFootprints;
use proxies::{build_loading_proxies, ensure_scene_visibility};
pub(crate) use readiness::visuals_ready;
use render::build_visuals;

use crate::character;

pub struct SceneVisualsPlugin;

impl Plugin for SceneVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AssetRoot>();
        if !app.world().contains_resource::<VisualCatalog>() {
            let root = app.world().resource::<AssetRoot>();
            app.insert_resource(VisualCatalog::open(root.path()));
        }
        app.add_systems(
            PostUpdate,
            (
                ensure_scene_visibility,
                build_visuals,
                build_loading_proxies,
                character::apply_skins,
            )
                .chain()
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}
