mod settings;

use bevy::prelude::{App, Plugin};
pub(crate) use settings::AnimationSettings;

use crate::console::ConsoleRegistry;

pub(crate) struct ServerAnimationPlugin;

impl Plugin for ServerAnimationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<AnimationSettings>();
        register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}

fn register(registry: &mut ConsoleRegistry) {
    let defaults = AnimationSettings::default();
    registry.setting(
        "walk.reference",
        defaults.walk_reference,
        |world| world.resource::<AnimationSettings>().walk_reference,
        |world, value| world.resource_mut::<AnimationSettings>().walk_reference = value,
    );
    registry.setting(
        "run.reference",
        defaults.run_reference,
        |world| world.resource::<AnimationSettings>().run_reference,
        |world, value| world.resource_mut::<AnimationSettings>().run_reference = value,
    );
}
