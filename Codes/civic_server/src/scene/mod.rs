mod market;

use bevy::prelude::*;

use market::setup_market;

pub(crate) struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_market);
    }
}
