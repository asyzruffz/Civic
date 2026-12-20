mod settings;
mod tuning;

pub(crate) use settings::AnimationSettings;

use bevy::prelude::{App, Plugin};
use tuning::*;

use crate::console::ConsoleRegistry;

pub(crate) struct ServerAnimationPlugin;

impl Plugin for ServerAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<AnimationSettings>();
        register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}
