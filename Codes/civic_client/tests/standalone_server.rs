//! Exercises a separately built production server without Cargo feature unification.

use bevy::{prelude::*, state::app::StatesPlugin};
use civic_game::{
    AssetRoot, CareerAction::*, GameData, Kit, Move, Outcome, Profession, Skill, Story,
};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, PROTOCOL_VERSION,
    ServerBootstrap, ServerReady, SessionChannel, SessionCommand, SessionOperation, SessionReply,
    SessionResult, TICK_DURATION,
};
use lightyear::{
    netcode::{NetcodeClient, client_plugin::NetcodeConfig},
    prelude::{
        Authentication, Client, Connect, Connected, Link, LocalAddr, MessageReceiver,
        MessageSender, PeerAddr, UdpIo, client::ClientPlugins,
    },
};
use serde_json::{from_str as json_from_str, to_writer as json_to_writer};
use std::{
    collections::VecDeque,
    env,
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, SocketAddr},
    process::{Child, Command, Stdio},
    sync::mpsc::channel,
    thread,
    time::{Duration, Instant},
};

const STUDENT: Profession = Profession(0);
const MUSICIAN: Profession = Profession(1);

struct Server(Child);

#[derive(Resource, Default)]
struct Observed {
    reply: Option<SessionReply>,
    route: VecDeque<Step>,
    direction: [f32; 3],
    waiting: bool,
    career_ready: bool,
    request_id: u64,
    states: usize,
    climbed_ramp: bool,
    last_position: Option<[f32; 3]>,
    last_state: Option<CharacterState>,
}

#[derive(Debug, Clone, Copy)]
enum Step {
    Walk(f32, f32),
    Board,
    Talk(&'static str),
    Start(Profession),
    RemoteStart,
    RemoteWork,
    RemoteClose,
    Respond,
    Inspect,
    Close,
    EquipSkill,
}

fn practice_music(world: &mut World, link: Entity) {
    use Step::*;
    let mut obs = world.resource_mut::<Observed>();
    if obs.waiting {
        let Some(reply) = obs.reply.take() else {
            return;
        };
        assert_eq!(reply.id, obs.request_id);
        let last = obs.route.pop_front().unwrap();
        match (last, &reply.result) {
            (Board, SessionResult::CareerBoard) => {}
            (RemoteStart | RemoteWork | RemoteClose, SessionResult::Rejected(reason)) => {
                assert!(reason.contains("Go to"))
            }
            (
                Talk(expected),
                SessionResult::Visit {
                    key,
                    greeting,
                    offers,
                    career,
                },
            ) => {
                assert_eq!(key, expected);
                if career.job.is_none() {
                    assert!(greeting.is_some());
                    assert!(offers.contains(if career.xp == 0 { &STUDENT } else { &MUSICIAN }));
                }
            }
            (Start(role), SessionResult::Career(c)) => {
                assert_eq!(c.job.as_ref().unwrap().role, role)
            }
            (Respond | Inspect, SessionResult::Career(c)) => assert!(c.job.is_some()),
            (Close, SessionResult::Career(c)) => {
                assert_eq!(c.report.as_ref().unwrap().outcome, Outcome::Full);
                assert!(c.job.is_none());
            }
            (EquipSkill, SessionResult::Career(c)) => {
                assert_eq!(c.active, MUSICIAN);
                assert_eq!(c.xp, 70);
                assert_eq!(c.quests.handoffs(Story(0)), &[MUSICIAN]);
                assert_eq!(c.quests.record(STUDENT).unwrap().delivered, 1);
                assert_eq!(
                    c.toolkit.equipped[0].name(
                        &GameData::load(&AssetRoot::new(concat!(
                            env!("CARGO_MANIFEST_DIR"),
                            "/../fixtures"
                        )))
                        .unwrap()
                    ),
                    "Read the Room"
                );
                obs.career_ready = true;
                return;
            }
            other => panic!("unexpected reply: {other:?}"),
        }
        obs.waiting = false;
        obs.reply = Some(reply);
    }
    while let Some(&Walk(x, z)) = obs.route.front() {
        let [px, _, pz] = obs.last_position.unwrap();
        let delta = Vec3::new(x - px, 0., z - pz);
        if delta.length() > 0.42 {
            obs.direction = delta.normalize().to_array();
            return;
        }
        obs.route.pop_front();
    }
    obs.direction = [0.; 3];
    let operation = match *obs.route.front().unwrap() {
        Board | Talk(_) => SessionOperation::Interact,
        Start(role) => SessionOperation::Career(Begin(role, Kit::Loan)),
        RemoteStart => SessionOperation::Career(Begin(STUDENT, Kit::Loan)),
        RemoteWork => SessionOperation::Career(Work(Move::Respond(0))),
        Inspect => SessionOperation::Career(Work(Move::Inspect)),
        Close | RemoteClose => SessionOperation::Career(Work(Move::Close)),
        Respond => {
            let job = match &obs.reply.as_ref().unwrap().result {
                SessionResult::Visit { career, .. } | SessionResult::Career(career) => {
                    career.job.as_ref().unwrap()
                }
                _ => panic!("expected active job"),
            };
            SessionOperation::Career(Work(Move::Respond(job.cue.unwrap())))
        }
        EquipSkill => SessionOperation::Career(Equip(Skill::pair(MUSICIAN)[0])),
        Walk(..) => unreachable!(),
    };
    obs.reply = None;
    obs.waiting = true;
    let request_id = obs.request_id;
    let mut sender = world
        .get_mut::<MessageSender<SessionCommand>>(link)
        .expect("session command channel");
    sender.send::<SessionChannel>(SessionCommand {
        id: request_id + 1,
        operation,
    });
    world.resource_mut::<Observed>().request_id += 1;
}

fn receive_state(
    mut receivers: Query<&mut MessageReceiver<CharacterState>>,
    mut replies: Query<&mut MessageReceiver<SessionReply>>,
    mut observed: ResMut<Observed>,
) {
    for mut receiver in &mut replies {
        for reply in receiver.receive() {
            observed.reply = Some(reply);
        }
    }
    for mut receiver in &mut receivers {
        for state in receiver.receive() {
            observed.states += 1;
            observed.last_position = Some(state.position);
            observed.last_state = Some(state);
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
#[ignore = "requires cargo build -p civic_headless in the same profile"]
fn independently_built_server_exchanges_gameplay_messages() {
    let test = env::current_exe().unwrap();
    let binary = test
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join(format!("civic_headless{}", env::consts::EXE_SUFFIX));
    let mut server = Server(
        Command::new(binary)
            .arg("--asset-root")
            .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap(),
    );
    let key = [83; 32];
    let input = server.0.stdin.as_mut().unwrap();
    json_to_writer(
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
    let (sender, receiver) = channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout)
            .read_line(&mut line)
            .map(|_| json_from_str::<ServerReady>(&line));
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
            tick_duration: TICK_DURATION,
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
    use Step::*;
    client.world_mut().resource_mut::<Observed>().route = [
        RemoteStart,
        Walk(0., 4.),
        Board,
        RemoteStart,
        Walk(3., 3.),
        Talk("quest.mara"),
        Start(STUDENT),
        RemoteWork,
        Walk(5., 0.),
        Talk("quest.display"),
        Respond,
        RemoteWork,
        Walk(6.4, -2.7),
        Talk("quest.desk"),
        Inspect,
        Respond,
        RemoteClose,
        Walk(3., 3.),
        Talk("quest.mara"),
        Close,
        Walk(-4., 3.),
        Talk("quest.alex"),
        Start(MUSICIAN),
        Walk(0., -2.),
        Walk(0., -7.),
        Talk("quest.stage"),
        Respond,
        Walk(0., -2.),
        Walk(5., 0.),
        Talk("quest.display"),
        Inspect,
        Respond,
        Walk(0., -2.),
        Walk(0., -7.),
        Talk("quest.stage"),
        Inspect,
        Respond,
        Walk(0., -2.),
        Walk(-4., 3.),
        Talk("quest.alex"),
        Close,
        EquipSkill,
    ]
    .into();
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut sequence = 0;
    let mut facing_probe = 0;
    let mut stopped_at = None;
    while Instant::now() < deadline {
        assert!(
            server.0.try_wait().unwrap().is_none(),
            "server exited unexpectedly"
        );
        client.update();
        if client.world().get::<Connected>(link).is_some() {
            let (last_state, career_ready) = {
                let observed = client.world().resource::<Observed>();
                (observed.last_state, observed.career_ready)
            };
            if let Some(state) = last_state {
                if facing_probe == 0 {
                    client.world_mut().resource_mut::<Observed>().direction = [1.0, 0.0, 0.0];
                    if state.position[0] > 5.0 && state.velocity[0].abs() < 0.01 {
                        assert!(state.facing[0] > 0.99, "blocked facing: {:?}", state.facing);
                        facing_probe = 1;
                        stopped_at = Some(Instant::now());
                    }
                } else if facing_probe == 1 {
                    client.world_mut().resource_mut::<Observed>().direction = [0.0; 3];
                    if stopped_at.unwrap().elapsed() >= Duration::from_millis(300) {
                        assert!(state.velocity[0].abs() < 0.01);
                        assert!(
                            state.facing[0] > 0.99,
                            "released facing: {:?}",
                            state.facing
                        );
                        facing_probe = 2;
                    }
                } else if facing_probe == 2 {
                    client.world_mut().resource_mut::<Observed>().direction = [-1.0, 0.0, 0.0];
                    if state.position[0] < 0.4 {
                        facing_probe = 3;
                    }
                } else if !career_ready {
                    practice_music(client.world_mut(), link);
                }
            }
            let observed = client.world().resource::<Observed>();
            let direction = observed.direction;
            sequence += 1;
            if let Some(mut sender) = client
                .world_mut()
                .get_mut::<MessageSender<MovementInput>>(link)
            {
                sender.send::<MovementChannel>(MovementInput {
                    sequence,
                    direction,
                    run: true,
                });
            }
            let observed = client.world().resource::<Observed>();
            if facing_probe == 3 && observed.climbed_ramp && observed.career_ready {
                return;
            }
        }
        thread::sleep(Duration::from_millis(5));
    }
    let observed = client.world().resource::<Observed>();
    panic!(
        "standalone session incomplete at request {}: connected={}, sent={sequence}, states={}, last_position={:?}",
        observed.request_id,
        client.world().get::<Connected>(link).is_some(),
        observed.states,
        observed.last_position
    );
}
