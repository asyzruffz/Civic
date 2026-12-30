use bevy::prelude::*;
use civic_protocol::{CharacterState, ServerReady, SessionCommand, SessionOperation, SessionReply};
use std::{
    io::Write,
    process::Child,
    sync::{Mutex, mpsc},
    thread,
    time::{Duration, Instant},
};

#[derive(Resource, Default)]
pub(crate) struct Session {
    pub(super) child: Option<Child>,
    pub(super) pending: Option<PendingServer>,
    pub(super) link: Option<Entity>,
    pub(super) started: Option<Instant>,
    pub ready: bool,
    pub scene_ready: bool,
    pub error: Option<String>,
    pub(super) latest: Option<CharacterState>,
    pub(super) sequence: u64,
    pub retry: bool,
    pub(super) request_id: u64,
    pub(super) requests: Vec<SessionCommand>,
    pub(super) replies: Vec<SessionReply>,
}

pub(super) struct PendingServer {
    pub(super) key: [u8; 32],
    pub(super) ready: Mutex<mpsc::Receiver<Result<ServerReady, String>>>,
}

impl Session {
    pub(crate) fn position(&self) -> Option<Vec3> {
        self.latest
            .as_ref()
            .map(|state| Vec3::from_array(state.position))
    }

    pub(super) fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            if let Some(mut stdin) = child.stdin.take() {
                let _ = stdin.write_all(b"shutdown\n");
            }
            let deadline = Instant::now() + Duration::from_secs(1);
            loop {
                match child.try_wait() {
                    Ok(Some(_)) => break,
                    _ if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
                    _ => {
                        let _ = child.kill();
                        let _ = child.wait();
                        break;
                    }
                }
            }
        }
        self.pending = None;
        self.link = None;
        self.started = None;
        self.ready = false;
        self.scene_ready = false;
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

    #[cfg(test)]
    pub(crate) fn inject_reply(&mut self, reply: SessionReply) {
        self.replies.push(reply);
    }

    #[cfg(test)]
    pub(crate) fn inject_position(&mut self, position: Vec3) {
        self.latest = Some(CharacterState {
            entity: civic_protocol::NetworkEntityId(1),
            position: position.to_array(),
            velocity: [0.; 3],
            facing: [0., 0., 1.],
            running: false,
        });
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop();
    }
}
