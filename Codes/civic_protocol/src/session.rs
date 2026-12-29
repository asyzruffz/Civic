use bevy::prelude::Resource;
use civic_game::{Career, CareerAction, Profession};
use serde::{Deserialize, Serialize};

/// Startup configuration sent to the server over its inherited standard input.
#[derive(Serialize, Deserialize)]
pub struct ServerBootstrap {
    pub port: u16,
    pub protocol_id: u64,
    pub key: [u8; 32],
}

/// Address of the bound server endpoint, reported over standard output.
#[derive(Serialize, Deserialize)]
pub struct ServerReady {
    pub port: u16,
}

/// A discrete request, identified within one connection.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionCommand {
    pub id: u64,
    pub operation: SessionOperation,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SessionOperation {
    OpenStorage(String),
    Interact,
    Console(String),
    Career(CareerAction),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SessionReply {
    pub id: u64,
    pub result: SessionResult,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum SessionResult {
    Storage {
        key: String,
        career: Box<Career>,
    },
    Travelled,
    Career(Box<Career>),
    CareerBoard,
    Visit {
        key: String,
        greeting: Option<String>,
        offers: Vec<Profession>,
        career: Box<Career>,
    },
    Dialogue {
        speaker: Option<String>,
        messages: Vec<String>,
    },
    Console {
        output: String,
        walk_reference: f32,
        run_reference: f32,
    },
    Rejected(String),
}

/// World speed represented by each locomotion clip at playback rate 1.
#[derive(Resource)]
pub struct AnimationSpeedSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSpeedSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}
