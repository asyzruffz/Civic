//! Headless session and server composition.

mod movement;
mod scene;

use bevy::prelude::*;
use civic_game::SimulationPlugin;
use civic_protocol::CivicProtocolPlugin;
use lightyear::prelude::server::ServerPlugins;
use std::time::Duration;

/// Installs the server networking and authoritative simulation facilities.
pub struct CivicServerPlugin;

impl Plugin for CivicServerPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ServerPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        })
        .add_plugins((
            CivicProtocolPlugin,
            SimulationPlugin,
            scene::SandboxPlugin,
            movement::ServerMovementPlugin,
        ));
    }
}
