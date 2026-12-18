use serde::{Deserialize, Serialize};

/// Identifies a session-owned entity independently of local ECS entity IDs.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
pub struct NetworkEntityId(pub u64);
