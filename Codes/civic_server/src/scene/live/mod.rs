//! Server-owned scene changes and complete state for joining clients.

mod edits;
mod process;
mod snapshot;

use bevy::prelude::*;
use civic_game::SceneLoadingSet;
pub use edits::{SceneEditStatus, SceneEdits};
use process::process;
use snapshot::{capture_root, publish};

pub(super) struct LiveScenesPlugin;

impl Plugin for LiveScenesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneEdits>()
            .add_systems(PreUpdate, process.after(SceneLoadingSet))
            .add_systems(Update, (capture_root, publish).chain());
    }
}
