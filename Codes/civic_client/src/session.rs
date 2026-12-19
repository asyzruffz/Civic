//! Client connection and server process lifecycle.

use crate::{character::LocallyControlled, flow::Screen};
use bevy::prelude::*;
use civic_game::{MoveIntent, Position, RunIntent, Velocity};
use civic_protocol::{
    CharacterState, CivicProtocolPlugin, MovementChannel, MovementInput, PROTOCOL_VERSION,
    ServerBootstrap, SessionChannel, SessionCommand, SessionOperation, SessionReply,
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

pub(crate) struct SessionPlugin;

#[derive(Resource, Default)]
pub(crate) struct Session {
    child: Option<Child>,
    link: Option<Entity>,
    started: Option<Instant>,
    pub ready: bool,
    pub error: Option<String>,
    latest: Option<CharacterState>,
    sequence: u64,
    pub retry: bool,
    request_id: u64,
    requests: Vec<SessionCommand>,
    replies: Vec<SessionReply>,
}

impl Session {
    fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"shutdown\n");
            }
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    _ if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        }
        self.link = None;
        self.started = None;
        self.ready = false;
        self.latest = None;
        self.sequence = 0;
        self.retry = false;
        self.request_id = 0;
        self.requests.clear();
        self.replies.clear();
    }

    pub fn request(&mut self, operation: SessionOperation) -> u64 {
        self.request_id = self.request_id.saturating_add(1);
        self.requests.push(SessionCommand {
            id: self.request_id,
            operation,
        });
        self.request_id
    }

    pub fn take_reply(&mut self, id: u64) -> Option<SessionReply> {
        let index = self.replies.iter().position(|reply| reply.id == id)?;
        Some(self.replies.remove(index))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        })
        .add_plugins(CivicProtocolPlugin)
        .init_resource::<Session>()
        .add_systems(OnEnter(Screen::Loading), start)
        .add_systems(OnEnter(Screen::Title), stop)
        .add_systems(
            Update,
            start
                .run_if(in_state(Screen::Loading))
                .run_if(retry_requested),
        )
        .add_systems(
            Update,
            (
                poll,
                receive_state,
                receive_replies,
                send_requests,
                apply_state,
            )
                .chain(),
        )
        .add_systems(FixedUpdate, send_input);
    }
}

fn start(mut commands: Commands, mut session: ResMut<Session>) {
    if session.error.is_some() && !session.retry {
        return;
    }
    if let Some(link) = session.link {
        commands.entity(link).despawn();
    }
    session.stop();
    session.retry = false;
    session.error = None;
    match start_process() {
        Ok((child, address, key)) => {
            let auth = Authentication::Manual {
                server_addr: address,
                client_id: 1,
                private_key: key,
                protocol_id: u64::from(PROTOCOL_VERSION),
            };
            match NetcodeClient::new(auth, NetcodeConfig::default()) {
                Ok(netcode) => {
                    let link = commands
                        .spawn((
                            Client,
                            Link::default(),
                            LocalAddr(SocketAddr::from((Ipv4Addr::LOCALHOST, 0))),
                            PeerAddr(address),
                            UdpIo::default(),
                            netcode,
                        ))
                        .id();
                    commands.trigger(Connect { entity: link });
                    session.child = Some(child);
                    session.link = Some(link);
                    session.started = Some(Instant::now());
                }
                Err(error) => {
                    let mut child = child;
                    let _ = child.kill();
                    let _ = child.wait();
                    session.error = Some(format!("Could not configure connection: {error}"));
                }
            }
        }
        Err(error) => session.error = Some(error),
    }
}

fn retry_requested(session: Res<Session>) -> bool {
    session.retry
}

fn start_process() -> Result<(Child, SocketAddr, [u8; 32]), String> {
    let executable = std::env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name(if cfg!(windows) {
            "civic_headless.exe"
        } else {
            "civic_headless"
        });
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).map_err(|error| error.to_string())?;
    let address = socket.local_addr().map_err(|error| error.to_string())?;
    drop(socket);
    let mut key = [0; 32];
    getrandom::fill(&mut key).map_err(|error| error.to_string())?;
    let bootstrap = ServerBootstrap {
        port: address.port(),
        protocol_id: u64::from(PROTOCOL_VERSION),
        key,
    };
    let mut command = Command::new(executable);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("Could not start server: {error}"))?;
    let result = (|| -> Result<(), String> {
        let stdin = child.stdin.as_mut().ok_or("Could not open server input")?;
        serde_json::to_writer(&mut *stdin, &bootstrap).map_err(|error| error.to_string())?;
        stdin.write_all(b"\n").map_err(|error| error.to_string())
    })();
    if let Err(error) = result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    Ok((child, address, key))
}

fn stop(mut commands: Commands, mut session: ResMut<Session>) {
    if let Some(link) = session.link {
        commands.entity(link).despawn();
    }
    session.stop();
    session.error = None;
}

fn poll(
    mut commands: Commands,
    mut session: ResMut<Session>,
    links: Query<(), With<Connected>>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let error = if session
        .child
        .as_mut()
        .is_some_and(|child| matches!(child.try_wait(), Ok(Some(_)) | Err(_)))
    {
        Some("The server exited unexpectedly.")
    } else if !session.ready
        && session
            .started
            .is_some_and(|start| start.elapsed() > Duration::from_secs(10))
    {
        Some("Could not connect to the server.")
    } else if session.ready && session.link.is_some_and(|link| links.get(link).is_err()) {
        Some("The server connection was lost.")
    } else {
        None
    };
    if let Some(error) = error {
        if let Some(link) = session.link {
            commands.entity(link).despawn();
        }
        session.stop();
        session.error = Some(error.into());
        if screen.get().is_gameplay() {
            next.set(Screen::Loading);
        }
    }
}

fn receive_state(
    mut session: ResMut<Session>,
    mut receivers: Query<&mut MessageReceiver<CharacterState>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut receiver) = receivers.get_mut(link) else {
        return;
    };
    for state in receiver.receive() {
        session.latest = Some(state);
        session.ready = true;
    }
}

fn receive_replies(
    mut session: ResMut<Session>,
    mut receivers: Query<&mut MessageReceiver<SessionReply>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut receiver) = receivers.get_mut(link) else {
        return;
    };
    session.replies.extend(receiver.receive());
}

fn send_requests(
    mut session: ResMut<Session>,
    mut senders: Query<&mut MessageSender<SessionCommand>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut sender) = senders.get_mut(link) else {
        return;
    };
    for request in session.requests.drain(..) {
        sender.send::<SessionChannel>(request);
    }
}

fn apply_state(
    session: Res<Session>,
    mut player: Query<(&mut Position, &mut Velocity, &mut RunIntent), With<LocallyControlled>>,
) {
    let Some(state) = session.latest else { return };
    let Ok((mut position, mut velocity, mut run)) = player.single_mut() else {
        return;
    };
    position.0 = Vec2::from_array(state.position);
    velocity.0 = Vec2::from_array(state.velocity);
    run.0 = state.running;
}

fn send_input(
    mut session: ResMut<Session>,
    player: Query<(&MoveIntent, &RunIntent), With<LocallyControlled>>,
    mut senders: Query<&mut MessageSender<MovementInput>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut sender) = senders.get_mut(link) else {
        return;
    };
    let (direction, run) = player
        .single()
        .map_or((Vec2::ZERO, false), |(direction, run)| (direction.0, run.0));
    session.sequence = session.sequence.saturating_add(1);
    sender.send::<MovementChannel>(MovementInput {
        sequence: session.sequence,
        direction: direction.to_array(),
        run,
    });
}
