//! Network-facing data shared by client and server adapters.

use serde::{Deserialize, Serialize};

/// Increment when the interpretation of the protocol changes incompatibly.
pub const PROTOCOL_VERSION: u32 = 1;

/// Identifies a session-owned entity independently of local ECS entity IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct NetworkEntityId(pub u64);

/// A held movement sample in world coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MovementInput {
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
