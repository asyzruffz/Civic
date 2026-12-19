use bevy::prelude::*;
use civic_protocol::ServerReady;
use civic_server::ServerListenerAddress;
use std::io::{self, Write};

pub struct ReadinessPlugin;

impl Plugin for ReadinessPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, announce);
    }
}

fn announce(address: Res<ServerListenerAddress>, mut announced: Local<bool>) {
    if *announced {
        return;
    }
    let Some(address) = address.0 else { return };
    let mut output = io::stdout().lock();
    if serde_json::to_writer(
        &mut output,
        &ServerReady {
            port: address.port(),
        },
    )
    .is_ok()
        && output.write_all(b"\n").is_ok()
        && output.flush().is_ok()
    {
        *announced = true;
    }
}
