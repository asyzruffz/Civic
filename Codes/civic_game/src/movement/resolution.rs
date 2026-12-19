use bevy::prelude::*;

/// The authoritative movement resolution stage of the fixed tick.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MovementResolution;
