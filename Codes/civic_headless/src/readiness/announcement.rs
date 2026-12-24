use bevy::prelude::*;
use civic_protocol::ServerReady;
use civic_server::{ServerListenerAddress, SessionSceneStatus};
use serde_json::to_writer as json_to_writer;
use std::io::{self, Write};

pub(super) fn announce(
    address: Res<ServerListenerAddress>,
    scene: Res<SessionSceneStatus>,
    mut announced: Local<bool>,
) {
    if *announced {
        return;
    }
    if !matches!(*scene, SessionSceneStatus::Ready) {
        return;
    }
    let Some(address) = address.0 else { return };
    let mut output = io::stdout().lock();
    if json_to_writer(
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
