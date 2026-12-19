use bevy::{prelude::*, state::app::StatesPlugin};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, ServerBootstrap,
    SessionChannel, SessionCommand, SessionOperation, SessionReply, SessionResult,
};
use lightyear::{
    netcode::{NetcodeClient, client_plugin::NetcodeConfig},
    prelude::{
        Authentication, Client, Connect, Connected, Link, LocalAddr, MessageReceiver,
        MessageSender, PeerAddr, UdpIo, client::ClientPlugins,
    },
};
use std::{
    io::Write,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn invalid_bootstrap_exits_with_failure() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_civic_headless"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(b"invalid\n").unwrap();
    assert!(!child.wait().unwrap().success());
}

#[derive(Resource, Default)]
struct Observed {
    moved: bool,
    status_received: bool,
    debug_enabled: bool,
    tuning_set: bool,
    bad_value_rejected: bool,
    out_of_range_rejected: bool,
    near_target: bool,
    stopped: bool,
    dialogue: bool,
}

fn read_messages(
    mut states: Query<&mut MessageReceiver<CharacterState>>,
    mut replies: Query<&mut MessageReceiver<SessionReply>>,
    mut observed: ResMut<Observed>,
) {
    for mut receiver in &mut states {
        for state in receiver.receive() {
            observed.moved |= state.position[0] > 0.05;
            observed.near_target |= state.position[0] > 2.0;
            observed.stopped |= observed.near_target && state.velocity == [0.0, 0.0];
        }
    }
    for mut receiver in &mut replies {
        for reply in receiver.receive() {
            observed.status_received |= reply.id == 2
                && matches!(reply.result, SessionResult::Console { ref output, .. } if output.contains("walk.speed"));
            observed.debug_enabled |= (reply.id == 2
                && matches!(reply.result, SessionResult::Console { ref output, .. } if output.contains("Debug: on")))
                || (reply.id == 3
                    && matches!(reply.result, SessionResult::Console { ref output, .. } if output.contains("on")));
            observed.tuning_set |= reply.id == 4
                && matches!(reply.result, SessionResult::Console { walk_reference, .. } if walk_reference == 4.0);
            observed.bad_value_rejected |= reply.id == 5
                && matches!(reply.result, SessionResult::Console { ref output, .. } if output.contains("between"));
            observed.out_of_range_rejected |=
                reply.id == 1 && matches!(reply.result, SessionResult::Rejected(_));
            observed.dialogue |=
                reply.id == 6 && matches!(reply.result, SessionResult::Dialogue { .. });
        }
    }
}

#[test]
fn child_server_handles_gameplay_and_shutdown() {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let address = socket.local_addr().unwrap();
    drop(socket);
    let key = [83; 32];
    let bootstrap = ServerBootstrap {
        port: address.port(),
        protocol_id: 9,
        key,
    };
    let mut child = Command::new(env!("CARGO_BIN_EXE_civic_headless"))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        serde_json::to_writer(&mut *stdin, &bootstrap).unwrap();
        stdin.write_all(b"\n").unwrap();
    }
    let mut server = Server(child);
    let mut client = App::new();
    client.add_plugins((MinimalPlugins, StatesPlugin));
    client.add_plugins(ClientPlugins {
        tick_duration: Duration::from_secs_f64(1.0 / 64.0),
    });
    client
        .add_plugins(CivicProtocolPlugin)
        .init_resource::<Observed>()
        .add_systems(Update, read_messages);
    client.finish();
    client.cleanup();
    let auth = Authentication::Manual {
        server_addr: address,
        client_id: 1,
        private_key: key,
        protocol_id: 9,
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
    let mut invalid_sent = false;
    let mut interaction_sent = false;
    let mut dialogue_sent = false;
    let mut debug_sent = false;
    let mut tuning_sent = false;
    let mut bad_value_sent = false;
    while Instant::now() < deadline {
        assert!(
            server.0.try_wait().unwrap().is_none(),
            "server exited before completing the session"
        );
        client.update();
        if client.world().get::<Connected>(link).is_some() {
            sequence += 1;
            let direction = if client.world().resource::<Observed>().near_target {
                [0.0, 0.0]
            } else {
                [1.0, 0.0]
            };
            if client.world().resource::<Observed>().bad_value_rejected
                && !client.world().resource::<Observed>().near_target
            {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<MovementInput>>(link)
                {
                    sender.send::<MovementChannel>(MovementInput {
                        sequence,
                        direction,
                        run: false,
                    });
                }
            }
            if !interaction_sent {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 1,
                        operation: SessionOperation::Interact,
                    });
                    interaction_sent = true;
                }
            }
            if client.world().resource::<Observed>().out_of_range_rejected && !invalid_sent {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 2,
                        operation: SessionOperation::Console("status".into()),
                    });
                    invalid_sent = true;
                }
            }
            if client.world().resource::<Observed>().status_received
                && !client.world().resource::<Observed>().debug_enabled
                && !debug_sent
            {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 3,
                        operation: SessionOperation::Console("debug civic".into()),
                    });
                    debug_sent = true;
                }
            }
            if client.world().resource::<Observed>().debug_enabled && !tuning_sent {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 4,
                        operation: SessionOperation::Console("set walk.reference 4".into()),
                    });
                    tuning_sent = true;
                }
            }
            if client.world().resource::<Observed>().tuning_set && !bad_value_sent {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 5,
                        operation: SessionOperation::Console("set walk.speed -1".into()),
                    });
                    bad_value_sent = true;
                }
            }
            if client.world().resource::<Observed>().stopped && !dialogue_sent {
                if let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
                {
                    sender.send::<SessionChannel>(SessionCommand {
                        id: 6,
                        operation: SessionOperation::Interact,
                    });
                    dialogue_sent = true;
                }
            }
        }
        if client.world().resource::<Observed>().dialogue {
            server
                .0
                .stdin
                .take()
                .unwrap()
                .write_all(b"shutdown\n")
                .unwrap();
            let deadline = Instant::now() + Duration::from_secs(3);
            while Instant::now() < deadline {
                if let Some(status) = server.0.try_wait().unwrap() {
                    assert!(status.success());
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            panic!("server did not shut down after its control stream closed");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("server did not complete movement and interaction before the deadline");
}
