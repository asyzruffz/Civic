use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use civic_protocol::ServerBootstrap;
use civic_server::{CivicServerPlugin, ServerTransportConfig};
use std::{
    io::{self, BufRead},
    net::{Ipv4Addr, SocketAddr},
    time::Duration,
};

mod shutdown;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input)?;
    let config: ServerBootstrap = serde_json::from_str(&input)?;

    App::new()
        .add_plugins(
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
                1.0 / 64.0,
            ))),
        )
        .add_plugins(StatesPlugin)
        .add_plugins(CivicServerPlugin)
        .add_plugins(shutdown::ShutdownPlugin)
        .insert_resource(ServerTransportConfig {
            address: SocketAddr::from((Ipv4Addr::LOCALHOST, config.port)),
            protocol_id: config.protocol_id,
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
        app.add_plugins((MinimalPlugins, StatesPlugin, CivicServerPlugin));
        app.finish();
        app.cleanup();
        app.update();
    }
}
