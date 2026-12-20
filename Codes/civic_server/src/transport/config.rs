use bevy::prelude::*;
use std::net::SocketAddr;

/// Connection details supplied by the process that owns this session.
#[derive(Resource)]
pub struct ServerTransportConfig {
    pub address: SocketAddr,
    pub protocol_id: u64,
    pub private_key: [u8; 32],
}

/// Address of the server's bound UDP socket.
#[derive(Resource, Default)]
pub struct ServerListenerAddress(pub Option<SocketAddr>);
