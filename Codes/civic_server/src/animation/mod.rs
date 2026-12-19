use bevy::prelude::{App, Plugin, Resource};

use crate::console::ConsoleRegistry;

pub(crate) struct ServerAnimationPlugin;

#[derive(Resource)]
pub(crate) struct AnimationSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}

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
