mod readiness;
mod shutdown;

use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use civic_game::AssetRoot;
use civic_protocol::{PROTOCOL_VERSION, ServerBootstrap};
use civic_server::{CivicServerPlugin, ServerTransportConfig};
use std::{
    io::{self, BufRead},
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input)?;
    let config: ServerBootstrap = serde_json::from_str(&input)?;
    if config.protocol_id != u64::from(PROTOCOL_VERSION) {
        return Err("incompatible protocol version".into());
    }

    let root = AssetRoot::default();
    App::new()
        .insert_resource(root.clone())
        .add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 64.0,
            ))),
            StatesPlugin,
            root.asset_plugin(),
        ))
        .add_plugins(CivicServerPlugin)
        .add_plugins(shutdown::ShutdownPlugin)
        .add_plugins(readiness::ReadinessPlugin)
        .insert_resource(ServerTransportConfig {
            address: SocketAddr::from((Ipv4Addr::LOCALHOST, config.port)),
            protocol_id: u64::from(PROTOCOL_VERSION),
            private_key: config.key,
        })
        .run();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headless_server_starts_and_updates() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            AssetRoot::default().asset_plugin(),
        ))
        .add_plugins(CivicServerPlugin);
        app.finish();
        app.cleanup();
        app.update();
    }
}
