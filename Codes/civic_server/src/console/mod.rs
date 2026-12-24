//! Server console dispatch and feature registrations.

mod builtins;
mod dispatch;
mod registry;
mod state;
#[cfg(test)]
mod tests;

use bevy::prelude::{App, Plugin};
pub(crate) use dispatch::execute;
#[cfg(test)]
use dispatch::value;
pub(crate) use registry::ConsoleRegistry;
pub(crate) use state::ConsoleState;

pub(crate) struct ServerConsolePlugin;

impl Plugin for ServerConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<ConsoleState>();
        builtins::register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}
