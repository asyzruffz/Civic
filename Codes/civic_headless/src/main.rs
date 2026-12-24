mod readiness;
mod shutdown;

use bevy::{app::ScheduleRunnerPlugin, prelude::*, state::app::StatesPlugin};
use civic_game::AssetRoot;
use civic_protocol::{PROTOCOL_VERSION, ServerBootstrap, TICK_DURATION};
use civic_server::{CivicServerPlugin, ServerTransportConfig};
use serde_json::from_str as json_from_str;
use std::{
    env,
    error::Error as StdError,
    io::{self, BufRead},
    net::{Ipv4Addr, SocketAddr},
};

fn main() -> Result<(), Box<dyn StdError>> {
    let mut input = String::new();
    io::stdin().lock().read_line(&mut input)?;
    let config: ServerBootstrap = json_from_str(&input)?;
    if config.protocol_id != u64::from(PROTOCOL_VERSION) {
        return Err("incompatible protocol version".into());
    }

    let mut args = env::args_os().skip(1);
    let root = match (args.next(), args.next(), args.next()) {
        (None, None, None) => AssetRoot::configured()?,
        (Some(flag), Some(path), None) if flag == "--asset-root" && !path.is_empty() => {
            AssetRoot::new(path)
        }
        _ => return Err("Usage: civic_headless [--asset-root PATH]".into()),
    };
    App::new()
        .insert_resource(root.clone())
        .add_plugins((
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(TICK_DURATION)),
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
        let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures"));
        app.insert_resource(root.clone());
        app.add_plugins((MinimalPlugins, StatesPlugin, root.asset_plugin()))
            .add_plugins(CivicServerPlugin);
        app.finish();
        app.cleanup();
        app.update();
    }
}
