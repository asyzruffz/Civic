mod console_command;
#[cfg(test)]
mod console_tests;
mod doors;
mod live;
mod venue;

pub(crate) use doors::travel;

use crate::console::ConsoleRegistry;
use bevy::prelude::*;
use console_command::register;
pub use live::{SceneEditStatus, SceneEdits};
pub use venue::SessionSceneStatus;
use venue::{activate_venue, setup_venue};

pub(crate) struct VenuePlugin;

impl Plugin for VenuePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<SessionSceneStatus>()
            .add_plugins(live::LiveScenesPlugin)
            .add_systems(Startup, setup_venue)
            .add_systems(Update, activate_venue);
        register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}

#[cfg(test)]
mod tests;
