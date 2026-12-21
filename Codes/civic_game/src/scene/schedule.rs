use bevy::prelude::*;

/// Scene requests are resolved and activated in this set before fixed simulation.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct SceneLoadingSet;
