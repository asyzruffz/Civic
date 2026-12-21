mod prefabs;
mod scene;
mod visuals;

pub(crate) use scene::{ClientScene, retry};
pub(crate) use visuals::SceneVisualsEnabled;
pub use visuals::SceneVisualsPlugin;

use crate::flow::Screen;
use bevy::prelude::*;
use scene::*;

pub(crate) struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientScene>()
            .add_systems(OnEnter(Screen::Loading), scene::load)
            .add_systems(Update, scene::check.run_if(in_state(Screen::Loading)))
            .add_systems(OnEnter(Screen::Title), scene::unload)
            .add_systems(OnEnter(Screen::Sandbox), setup)
            .add_systems(OnExit(Screen::Sandbox), cleanup);
    }
}
