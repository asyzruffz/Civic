//! Exercises a separately built production server without Cargo feature unification.

use bevy::{prelude::*, state::app::StatesPlugin};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, PROTOCOL_VERSION,
    ServerBootstrap, ServerReady,
};
use lightyear::{
    netcode::{NetcodeClient, client_plugin::NetcodeConfig},
    prelude::{
        Authentication, Client, Connect, Connected, Link, LocalAddr, MessageReceiver,
        MessageSender, PeerAddr, UdpIo, client::ClientPlugins,
    },
};
use std::{
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, SocketAddr},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

struct Server(Child);

#[derive(Resource, Default)]
struct Observed {
    states: usize,
    climbed_ramp: bool,
    last_position: Option<[f32; 3]>,
}

fn receive_state(
    mut receivers: Query<&mut MessageReceiver<CharacterState>>,
    mut observed: ResMut<Observed>,
) {
    for mut receiver in &mut receivers {
        for state in receiver.receive() {
            observed.states += 1;
            observed.last_position = Some(state.position);
            observed.climbed_ramp |= state.position[1] > 0.2
                && state.position[2] < -3.0
                && state.velocity[1] > 0.0
                && state.velocity[2] < 0.0;
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
#[ignore = "requires a separately built server in CIVIC_HEADLESS_TEST_BINARY"]
fn independently_built_server_exchanges_gameplay_messages() {
    let binary = std::env::var_os("CIVIC_HEADLESS_TEST_BINARY")
        .expect("set CIVIC_HEADLESS_TEST_BINARY to a separately built server");
    let mut server = Server(
        Command::new(binary)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    let key = [83; 32];
    let input = server.0.stdin.as_mut().unwrap();
    serde_json::to_writer(
        &mut *input,
        &ServerBootstrap {
            port: 0,
            protocol_id: u64::from(PROTOCOL_VERSION),
            key,
        },
    )
    .unwrap();
    input.write_all(b"\n").unwrap();

    let stdout = server.0.stdout.take().unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout)
            .read_line(&mut line)
            .map(|_| serde_json::from_str::<ServerReady>(&line));
        let _ = sender.send(result);
    });
    let ready = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("server startup timed out")
        .expect("reading server readiness failed")
        .expect("invalid server readiness");
    assert_ne!(ready.port, 0);
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, ready.port));

    let mut client = App::new();
    client
        .add_plugins((MinimalPlugins, StatesPlugin))
        .add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        })
        .add_plugins(CivicProtocolPlugin)
        .init_resource::<Observed>()
        .add_systems(Update, receive_state);
    client.finish();
    client.cleanup();
    let auth = Authentication::Manual {
        server_addr: address,
        client_id: 1,
        private_key: key,
        protocol_id: u64::from(PROTOCOL_VERSION),
    };
    let link = client
        .world_mut()
        .spawn((
            Client,
            Link::default(),
            LocalAddr(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))),
            PeerAddr(address),
            UdpIo::default(),
            NetcodeClient::new(auth, NetcodeConfig::default()).unwrap(),
        ))
        .id();
    client.world_mut().trigger(Connect { entity: link });
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut sequence = 0;
    while Instant::now() < deadline {
        assert!(
            server.0.try_wait().unwrap().is_none(),
            "server exited unexpectedly"
        );
        client.update();
        if client.world().get::<Connected>(link).is_some() {
            sequence += 1;
            if let Some(mut sender) = client
                .world_mut()
                .get_mut::<MessageSender<MovementInput>>(link)
            {
                sender.send::<MovementChannel>(MovementInput {
                    sequence,
                    direction: [0.0, 0.0, -1.0],
                    run: false,
                });
            }
            if client.world().resource::<Observed>().climbed_ramp {
                return;
            }
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let observed = client.world().resource::<Observed>();
    panic!(
        "client did not receive movement state from the separately built server: connected={}, sent={sequence}, states={}, last_position={:?}",
        client.world().get::<Connected>(link).is_some(),
        observed.states,
        observed.last_position
    );
}
