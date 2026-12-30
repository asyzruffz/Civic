mod lifecycle;
mod prefabs;
#[cfg(test)]
mod tests;
mod visuals;

pub(crate) use lifecycle::{ClientScene, retry};
pub(crate) use visuals::{LoadingFootprints, visuals_ready};
pub use visuals::{SceneVisualsPlugin, VisualCatalog};

use crate::flow::Screen;
use bevy::prelude::*;
use lifecycle::*;

pub(crate) struct SessionScenePlugin;

impl Plugin for SessionScenePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientScene>()
            .add_systems(OnEnter(Screen::Loading), load)
            .add_systems(Update, check.run_if(in_state(Screen::Loading)))
            .add_systems(OnEnter(Screen::Title), unload)
            .add_systems(OnEnter(Screen::Gameplay), setup)
            .add_systems(OnExit(Screen::Gameplay), cleanup);
    }
}
