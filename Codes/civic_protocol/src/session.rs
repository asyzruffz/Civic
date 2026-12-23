use civic_game::{Career, CareerAction};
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
    Career(Box<Career>),
    CareerBoard,
    Visit {
        key: String,
        greeting: Option<String>,
        offers: Vec<civic_game::Profession>,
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
