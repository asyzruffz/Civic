//! Server-side movement presentation state and tuning.

use civic_game::MovementSettings;

use crate::console::ConsoleRegistry;

pub(super) fn register_console(registry: &mut ConsoleRegistry) {
    let defaults = MovementSettings::default();
    registry.setting(
        "walk.speed",
        defaults.walk_speed,
        |world| world.resource::<MovementSettings>().walk_speed,
        |world, value| world.resource_mut::<MovementSettings>().walk_speed = value,
    );
    registry.setting(
        "run.speed",
        defaults.run_speed,
        |world| world.resource::<MovementSettings>().run_speed,
        |world, value| world.resource_mut::<MovementSettings>().run_speed = value,
    );
}
