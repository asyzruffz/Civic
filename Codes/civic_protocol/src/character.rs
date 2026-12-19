use serde::{Deserialize, Serialize};

pub use crate::entity::NetworkEntityId;

/// A held movement sample in world coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MovementInput {
    /// Monotonically increasing within one connection.
    pub sequence: u64,
    pub direction: [f32; 2],
    pub run: bool,
}

/// State published after authoritative movement resolution.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CharacterState {
    pub entity: NetworkEntityId,
    pub position: [f32; 2],
    pub velocity: [f32; 2],
    pub running: bool,
}
