//! Typed asset ownership, dependency readiness, and recoverable loading failures.

use bevy::prelude::*;

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub enum AssetStatus {
    #[default]
    Loading,
    Ready,
    Failed(String),
}
