use super::{ServerListenerAddress, ServerTransportConfig};
use crate::CivicServerPlugin;
use bevy::{prelude::*, state::app::StatesPlugin};
use civic_game::{AssetRoot, MoveIntent, Position};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, TICK_DURATION,
};
use lightyear::{
    netcode::{NetcodeClient, client_plugin::NetcodeConfig as ClientConfig},
    prelude::{
        Authentication, Client, Connect, Connected, Link, MessageReceiver, MessageSender, PeerAddr,
        UdpIo, client::ClientPlugins,
    },
    prelude::{LocalAddr, server::*},
};
use std::{
    net::{Ipv4Addr, SocketAddr},
    thread,
    time::{Duration, Instant},
};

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
    server.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
    server.add_plugins((
        MinimalPlugins,
        StatesPlugin,
        AssetPlugin {
            file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures").into(),
            ..default()
        },
    ));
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
        tick_duration: TICK_DURATION,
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
                    direction: [1.0, 0.0, 0.0],
                    run: false,
                });
            }
            moved |= client.world().resource::<ReceivedMovement>().0;
        }
        if moved {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    let mut query = server.world_mut().query::<(&Position, &MoveIntent)>();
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
