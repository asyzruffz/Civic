mod tuning;

pub(crate) use civic_protocol::AnimationSpeedSettings as AnimationSettings;

use crate::console::ConsoleRegistry;
use bevy::prelude::{App, Plugin};
use tuning::*;

pub(crate) struct ServerAnimationPlugin;

impl Plugin for ServerAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<AnimationSettings>();
        register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}
