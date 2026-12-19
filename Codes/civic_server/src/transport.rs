//! Lightyear server transport configuration.

use bevy::prelude::*;
use lightyear::netcode::NetcodeServer;
use lightyear::prelude::{Connected, Disconnect, Linked, LocalAddr, server::*};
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

pub(crate) struct ServerTransportPlugin;

impl Plugin for ServerTransportPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ServerListenerAddress>()
            .add_systems(Startup, start_server)
            .add_systems(Update, record_listener_address)
            .add_observer(restrict_connections);
    }
}

fn record_listener_address(
    listeners: Query<&LocalAddr, (With<ServerUdpIo>, With<Linked>)>,
    mut address: ResMut<ServerListenerAddress>,
) {
    address.0 = listeners.iter().next().map(|addr| addr.0);
}

fn restrict_connections(
    trigger: On<Add<Connected>>,
    clients: Query<Entity, (With<ClientOf>, With<Connected>)>,
    mut commands: Commands,
) {
    if clients.get(trigger.entity).is_ok() && clients.iter().any(|client| client != trigger.entity)
    {
        commands.trigger(Disconnect {
            entity: trigger.entity,
        });
    }
}

fn start_server(mut commands: Commands, config: Option<Res<ServerTransportConfig>>) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CivicServerPlugin;
    use bevy::state::app::StatesPlugin;
    use civic_protocol::{CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput};
    use lightyear::netcode::{NetcodeClient, client_plugin::NetcodeConfig as ClientConfig};
    use lightyear::prelude::{
        Authentication, Client, Connect, Connected, Link, MessageReceiver, MessageSender, PeerAddr,
        UdpIo, client::ClientPlugins,
    };
    use std::net::{Ipv4Addr, SocketAddr};
    use std::time::{Duration, Instant};

    #[derive(Resource, Default)]
    struct ReceivedMovement(bool);

    fn receive_state(
        mut receivers: Query<&mut MessageReceiver<CharacterState>>,
        mut received: ResMut<ReceivedMovement>,
    ) {
        for mut receiver in &mut receivers {
            received.0 |= receiver.receive().any(|state| state.position[0] > 0.05);
        }
    }

    #[test]
    fn loopback_client_can_move_server_character() {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let key = [17; 32];
        let mut server = App::new();
        server.add_plugins((MinimalPlugins, StatesPlugin));
        server.insert_resource(ServerTransportConfig {
            address,
            protocol_id: 5,
            private_key: key,
        });
        server.add_plugins(CivicServerPlugin);
        server.finish();
        server.cleanup();
        server.update();
        let address = server
            .world()
            .resource::<ServerListenerAddress>()
            .0
            .expect("server bound");

        let mut client = App::new();
        client.add_plugins((MinimalPlugins, StatesPlugin));
        client.add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        });
        client.add_plugins(CivicProtocolPlugin);
        client
            .init_resource::<ReceivedMovement>()
            .add_systems(Update, receive_state);
        client.finish();
        client.cleanup();
        let auth = Authentication::Manual {
            server_addr: address,
            client_id: 1,
            private_key: key,
            protocol_id: 5,
        };
        let link = client
            .world_mut()
            .spawn((
                Client,
                Link::default(),
                LocalAddr(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))),
                PeerAddr(address),
                UdpIo::default(),
                NetcodeClient::new(auth, ClientConfig::default()).unwrap(),
            ))
            .id();
        client.world_mut().trigger(Connect { entity: link });
        let deadline = Instant::now() + Duration::from_secs(5);
        let mut sequence = 0;
        let mut moved = false;
        while Instant::now() < deadline {
            server.update();
            client.update();
            if client.world().get::<Connected>(link).is_some() {
                sequence += 1;
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<MovementInput>>(link)
                {
                    sender.send::<MovementChannel>(MovementInput {
                        sequence,
                        direction: [1.0, 0.0],
                        run: false,
                    });
                }
                moved |= client.world().resource::<ReceivedMovement>().0;
            }
            if moved {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        let mut query = server
            .world_mut()
            .query::<(&civic_game::Position, &civic_game::MoveIntent)>();
        let positions = query
            .iter(server.world())
            .map(|(p, i)| (p.0, i.0))
            .collect::<Vec<_>>();
        let mut query = server.world_mut().query_filtered::<(
            Has<Connected>,
            Has<MessageReceiver<MovementInput>>,
            Has<MessageSender<CharacterState>>,
        ), With<ClientOf>>();
        let clients = query.iter(server.world()).collect::<Vec<_>>();
        assert!(
            moved,
            "client did not receive movement state; connected={}, positions={positions:?}, server clients={clients:?}",
            client.world().get::<Connected>(link).is_some()
        );
    }
}
