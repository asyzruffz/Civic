//! Headless session and server composition.

mod animation;
mod console;
mod input;
mod movement;
mod scene;
mod session;
mod transport;

use bevy::prelude::*;
use civic_game::{CivicScenePlugin, MovementPlugin};
use civic_protocol::CivicProtocolPlugin;
use lightyear::prelude::server::ServerPlugins;
use std::time::Duration;

pub use scene::{SceneEditStatus, SceneEdits, SessionSceneStatus};
pub use transport::{ServerListenerAddress, ServerTransportConfig};

/// Installs the server networking and authoritative simulation facilities.
pub struct CivicServerPlugin;

impl Plugin for CivicServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ServerPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        })
        .add_plugins((
            CivicProtocolPlugin,
            CivicScenePlugin,
            MovementPlugin,
            animation::ServerAnimationPlugin,
            console::ServerConsolePlugin,
            scene::SandboxPlugin,
            input::ServerInputPlugin,
            movement::ServerMovementPlugin,
            session::SessionPlugin,
            transport::ServerTransportPlugin,
        ));
    }
}
