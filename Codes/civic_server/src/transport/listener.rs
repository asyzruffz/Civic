use super::{ServerListenerAddress, ServerTransportConfig};

use bevy::prelude::*;
use lightyear::netcode::NetcodeServer;
use lightyear::prelude::{Linked, LocalAddr, server::*};

pub(super) fn record_listener_address(
    listeners: Query<&LocalAddr, (With<ServerUdpIo>, With<Linked>)>,
    mut address: ResMut<ServerListenerAddress>,
) {
    address.0 = listeners.iter().next().map(|addr| addr.0);
}

pub(super) fn start_server(mut commands: Commands, config: Option<Res<ServerTransportConfig>>) {
    let Some(config) = config else { return };
    let server = commands
        .spawn((
            Endpoint::default(),
            NetcodeServer::new(NetcodeConfig {
                protocol_id: config.protocol_id,
                private_key: config.private_key,
                ..default()
            }),
            LocalAddr(config.address),
            ServerUdpIo,
        ))
        .id();
    commands.trigger(Start { entity: server });
}
