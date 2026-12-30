use crate::session::Session;
use bevy::prelude::*;
use civic_game::{Career, CareerAction, GameData};
use civic_protocol::SessionOperation;

#[derive(Event)]
pub(crate) struct StorageRequested {
    pub id: u64,
    pub key: String,
    pub position: Vec3,
}

#[derive(Event)]
pub(crate) struct StorageGranted {
    pub id: u64,
    pub key: String,
    pub position: Option<Vec3>,
    pub career: Box<Career>,
}

#[derive(Event)]
pub(crate) struct AssignmentChanged {
    pub started: bool,
    pub moved: bool,
    pub ended: bool,
}

#[derive(Resource)]
pub(crate) struct GameplayState {
    pub career: Career,
    pub pending: Option<u64>,
    pub error: Option<String>,
}

impl GameplayState {
    pub(crate) fn new(data: &GameData) -> Self {
        Self {
            career: Career::new(data.rules.starter),
            pending: None,
            error: None,
        }
    }

    pub(crate) fn submit(&mut self, session: &mut Session, action: CareerAction) {
        self.error = None;
        self.pending = Some(session.request(SessionOperation::Career(action)));
    }
}
