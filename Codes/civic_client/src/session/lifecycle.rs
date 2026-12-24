//! Client connection and server process lifecycle.

use super::state::{PendingServer, Session};
use crate::flow::Screen;
use bevy::prelude::*;
use civic_game::AssetRoot;
use civic_protocol::{PROTOCOL_VERSION, ServerBootstrap, ServerReady};
use getrandom::fill as fill_random;
use lightyear::{
    netcode::{NetcodeClient, client_plugin::NetcodeConfig},
    prelude::{Authentication, Client, Connect, Connected, Link, LocalAddr, PeerAddr, UdpIo},
};
use serde_json::{from_str as json_from_str, to_writer as json_to_writer};
use std::{
    env,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddr},
    process::{Child, Command, Stdio},
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

pub(super) fn start(mut commands: Commands, mut session: ResMut<Session>, root: Res<AssetRoot>) {
    if session.error.is_some() && !session.retry {
        return;
    }
    if let Some(link) = session.link {
        commands.entity(link).despawn();
    }
    session.stop();
    session.retry = false;
    session.error = None;
    match start_process(&root) {
        Ok((child, pending)) => {
            session.child = Some(child);
            session.pending = Some(pending);
            session.started = Some(Instant::now());
        }
        Err(error) => session.error = Some(error),
    }
}

pub(super) fn retry_requested(session: Res<Session>) -> bool {
    session.retry
}

fn start_process(root: &AssetRoot) -> Result<(Child, PendingServer), String> {
    let executable = env::current_exe()
        .map_err(|error| error.to_string())?
        .with_file_name(if cfg!(windows) {
            "civic_headless.exe"
        } else {
            "civic_headless"
        });
    let mut key = [0; 32];
    fill_random(&mut key).map_err(|error| error.to_string())?;
    let bootstrap = ServerBootstrap {
        port: 0,
        protocol_id: u64::from(PROTOCOL_VERSION),
        key,
    };
    let mut command = Command::new(executable);
    command
        .arg("--asset-root")
        .arg(root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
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
        json_to_writer(&mut *stdin, &bootstrap).map_err(|error| error.to_string())?;
        stdin.write_all(b"\n").map_err(|error| error.to_string())
    })();
    if let Err(error) = result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(error);
    }
    let stdout = child.stdout.take().expect("piped server output");
    let (sender, receiver) = mpsc::channel();
    thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout)
            .take(1024)
            .read_line(&mut line)
            .map_err(|error| error.to_string())
            .and_then(|_| json_from_str::<ServerReady>(&line).map_err(|error| error.to_string()))
            .and_then(|ready| {
                if ready.port == 0 {
                    Err("server reported an invalid port".into())
                } else {
                    Ok(ready)
                }
            });
        let _ = sender.send(result);
    });
    Ok((
        child,
        PendingServer {
            key,
            ready: Mutex::new(receiver),
        },
    ))
}

pub(super) fn stop(mut commands: Commands, mut session: ResMut<Session>) {
    if let Some(link) = session.link {
        commands.entity(link).despawn();
    }
    session.stop();
    session.error = None;
}

pub(super) fn poll(
    mut commands: Commands,
    mut session: ResMut<Session>,
    links: Query<(), With<Connected>>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
) {
    let startup = session.pending.as_ref().and_then(|pending| {
        match pending.ready.lock().unwrap().try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err("server readiness stream closed".into()))
            }
        }
    });
    let mut startup_error = None;
    if let Some(result) = startup {
        let pending = session.pending.take().unwrap();
        match result {
            Ok(ready) => {
                let address = SocketAddr::from((Ipv4Addr::LOCALHOST, ready.port));
                let auth = Authentication::Manual {
                    server_addr: address,
                    client_id: 1,
                    private_key: pending.key,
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
                        session.link = Some(link);
                    }
                    Err(error) => {
                        startup_error = Some(format!("Could not configure connection: {error}"))
                    }
                }
            }
            Err(error) => startup_error = Some(format!("Could not start server: {error}")),
        }
    }
    let error = if let Some(error) = startup_error {
        Some(error)
    } else if session
        .child
        .as_mut()
        .is_some_and(|child| matches!(child.try_wait(), Ok(Some(_)) | Err(_)))
    {
        Some("The server exited unexpectedly.".into())
    } else if !session.ready
        && session
            .started
            .is_some_and(|start| start.elapsed() > Duration::from_secs(10))
    {
        Some("Could not connect to the server.".into())
    } else if session.ready && session.link.is_some_and(|link| links.get(link).is_err()) {
        Some("The server connection was lost.".into())
    } else {
        None
    };
    if let Some(error) = error {
        if let Some(link) = session.link {
            commands.entity(link).despawn();
        }
        session.stop();
        session.error = Some(error);
        if screen.get().is_gameplay() {
            next.set(Screen::Loading);
        }
    }
}
