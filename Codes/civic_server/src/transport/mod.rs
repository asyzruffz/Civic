mod config;
mod connections;
mod listener;
#[cfg(test)]
mod tests;

pub use config::{ServerListenerAddress, ServerTransportConfig};

use bevy::prelude::*;
use connections::*;
use listener::*;

pub(crate) struct ServerTransportPlugin;

impl Plugin for ServerTransportPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ServerListenerAddress>()
            .add_systems(Startup, start_server)
            .add_systems(Update, record_listener_address)
            .add_observer(restrict_connections);
    }
}
