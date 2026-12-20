use bevy::{app::ScheduleRunnerPlugin, asset::AssetPlugin, prelude::*, state::app::StatesPlugin};
use civic_protocol::{PROTOCOL_VERSION, ServerBootstrap};
use civic_server::{CivicServerPlugin, ServerTransportConfig};
use std::{
    io::{self, BufRead},
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

mod readiness;
mod shutdown;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input)?;
    let config: ServerBootstrap = serde_json::from_str(&input)?;
    if config.protocol_id != u64::from(PROTOCOL_VERSION) {
        return Err("incompatible protocol version".into());
    }

    App::new()
        .add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 64.0,
            ))),
            StatesPlugin,
            AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets").into(),
                ..default()
            },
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
        app.add_plugins((MinimalPlugins, StatesPlugin, AssetPlugin::default()))
            .add_plugins(CivicServerPlugin);
        app.finish();
        app.cleanup();
        app.update();
    }
}
