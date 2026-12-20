mod market;
mod scene;
mod targets;
mod visuals;

pub use visuals::SceneVisualsPlugin;

use crate::flow::Screen;
use bevy::prelude::*;
use scene::*;

pub(crate) struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Sandbox), setup)
            .add_systems(OnExit(Screen::Sandbox), cleanup);
    }
}
