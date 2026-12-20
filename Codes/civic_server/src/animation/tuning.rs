use super::*;

use crate::console::ConsoleRegistry;

pub(super) fn register(registry: &mut ConsoleRegistry) {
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
