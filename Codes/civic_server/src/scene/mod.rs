mod console_command;
#[cfg(test)]
mod console_tests;
mod live;
mod market;

use crate::console::ConsoleRegistry;
use bevy::prelude::*;

use console_command::register;
pub use live::{SceneEditStatus, SceneEdits};
pub use market::SessionSceneStatus;
use market::{activate_market, setup_market};

pub(crate) struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<SessionSceneStatus>()
            .add_plugins(live::LiveScenesPlugin)
            .add_systems(Startup, setup_market)
            .add_systems(Update, activate_market);
        register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}

#[cfg(test)]
mod tests;
