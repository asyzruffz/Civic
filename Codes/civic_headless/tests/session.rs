use bevy::{prelude::*, state::app::StatesPlugin};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, PROTOCOL_VERSION,
    SceneSnapshot, ServerBootstrap, ServerReady, SessionChannel, SessionCommand, SessionOperation,
    SessionReply, SessionResult,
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

fn read_address(child: &mut Child) -> SocketAddr {
    let stdout = child.stdout.take().unwrap();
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
        .expect("server readiness timed out")
        .unwrap()
        .unwrap();
    assert_ne!(ready.port, 0);
    SocketAddr::from((Ipv4Addr::LOCALHOST, ready.port))
}

fn spawn_server(protocol_id: u64) -> Server {
    let mut server = Server(
        Command::new(env!("CARGO_BIN_EXE_civic_headless"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    let stdin = server.0.stdin.as_mut().unwrap();
    serde_json::to_writer(
        &mut *stdin,
        &ServerBootstrap {
            port: 0,
            protocol_id,
            key: [42; 32],
        },
    )
    .unwrap();
    stdin.write_all(b"\n").unwrap();
    server
}

#[test]
fn server_rejects_incompatible_protocol() {
    let mut server = spawn_server(u64::from(PROTOCOL_VERSION) + 1);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = server.0.try_wait().unwrap() {
            assert!(!status.success());
            let mut line = String::new();
            BufReader::new(server.0.stdout.take().unwrap())
                .read_line(&mut line)
                .unwrap();
            assert!(line.is_empty());
            break;
        }
        assert!(
            Instant::now() < deadline,
            "incompatible server did not exit"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn concurrent_servers_bind_distinct_ports() {
    let mut first = spawn_server(u64::from(PROTOCOL_VERSION));
    let mut second = spawn_server(u64::from(PROTOCOL_VERSION));
    let first_address = read_address(&mut first.0);
    let second_address = read_address(&mut second.0);
    assert_ne!(first_address, second_address);
    assert!(first.0.try_wait().unwrap().is_none());
    assert!(second.0.try_wait().unwrap().is_none());
}

#[derive(Resource, Default)]
struct Observed {
    scene_snapshot: bool,
    scene_added: bool,
    scene_removed: bool,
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
    mut scenes: Query<&mut MessageReceiver<SceneSnapshot>>,
    mut observed: ResMut<Observed>,
) {
    for mut receiver in &mut scenes {
        for snapshot in receiver.receive() {
            observed.scene_snapshot |= snapshot.revision == 0 && snapshot.placements.is_empty();
            observed.scene_added |= snapshot.revision == 1
                && snapshot.placements.iter().any(|placement| {
                    placement.slot == "event-stall"
                        && placement.seed == Some(123)
                        && !placement.footprints.is_empty()
                });
            observed.scene_removed |= snapshot.revision == 2 && snapshot.placements.is_empty();
        }
    }
    for mut receiver in &mut states {
        for state in receiver.receive() {
            observed.moved |= state.position[0] > 0.05;
            observed.near_target |= state.position[0] > 2.0;
            observed.stopped |= observed.near_target && state.velocity == [0.0, 0.0, 0.0];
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
            observed.dialogue |= reply.id == 6
                && matches!(
                    reply.result,
                    SessionResult::Dialogue { .. }
                        | SessionResult::Visit {
                            greeting: Some(_),
                            ..
                        }
                );
        }
    }
}

#[test]
fn child_server_handles_gameplay_and_shutdown() {
    let key = [83; 32];
    let bootstrap = ServerBootstrap {
        port: 0,
        protocol_id: u64::from(PROTOCOL_VERSION),
        key,
    };
    let mut child = Command::new(env!("CARGO_BIN_EXE_civic_headless"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        serde_json::to_writer(&mut *stdin, &bootstrap).unwrap();
        stdin.write_all(b"\n").unwrap();
    }
    let mut server = Server(child);
    let address = read_address(&mut server.0);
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
    let mut invalid_sent = false;
    let mut interaction_sent = false;
    let mut dialogue_sent = false;
    let mut debug_sent = false;
    let mut tuning_sent = false;
    let mut bad_value_sent = false;
    let mut scene_add_sent = false;
    let mut scene_remove_sent = false;
    while Instant::now() < deadline {
        assert!(
            server.0.try_wait().unwrap().is_none(),
            "server exited before completing the session"
        );
        client.update();
        if client.world().get::<Connected>(link).is_some() {
            sequence += 1;
            let direction = if client.world().resource::<Observed>().near_target {
                [0.0, 0.0, 0.0]
            } else {
                [1.0, 0.0, 0.0]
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
            if client.world().resource::<Observed>().dialogue
                && !scene_add_sent
                && let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
            {
                sender.send::<SessionChannel>(SessionCommand {
                    id: 7,
                    operation: SessionOperation::Console(
                        "scene add event-stall props.stall 0 0 28 123".into(),
                    ),
                });
                scene_add_sent = true;
            }
            if client.world().resource::<Observed>().scene_added
                && !scene_remove_sent
                && let Some(mut sender) = client
                    .world_mut()
                    .get_mut::<MessageSender<SessionCommand>>(link)
            {
                sender.send::<SessionChannel>(SessionCommand {
                    id: 8,
                    operation: SessionOperation::Console("scene remove event-stall".into()),
                });
                scene_remove_sent = true;
            }
        }
        if client.world().resource::<Observed>().dialogue
            && client.world().resource::<Observed>().scene_snapshot
            && client.world().resource::<Observed>().scene_removed
        {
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
