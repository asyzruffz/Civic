//! Server console dispatch and feature registrations.
mod builtins;

use bevy::prelude::{App, Plugin, Resource, World};
use std::collections::BTreeMap;

#[derive(Resource)]
pub(crate) struct ConsoleState {
    pub debug: bool,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            debug: cfg!(debug_assertions),
        }
    }
}

type Handler = fn(&[&str], &mut World) -> String;

struct Command {
    usage: &'static str,
    handler: Handler,
}

#[derive(Clone, Copy)]
struct Setting {
    default: f32,
    get: fn(&World) -> f32,
    set: fn(&mut World, f32),
}

#[derive(Resource, Default)]
pub(crate) struct ConsoleRegistry {
    commands: BTreeMap<&'static str, Command>,
    settings: BTreeMap<&'static str, Setting>,
}

pub(crate) struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ConsoleRegistry>()
            .init_resource::<ConsoleState>();
        builtins::register(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
    }
}

impl ConsoleRegistry {
    pub(crate) fn command(&mut self, name: &'static str, usage: &'static str, handler: Handler) {
        assert!(
            self.commands
                .insert(name, Command { usage, handler })
                .is_none(),
            "duplicate console command: {name}"
        );
    }

    pub(crate) fn setting(
        &mut self,
        name: &'static str,
        default: f32,
        get: fn(&World) -> f32,
        set: fn(&mut World, f32),
    ) {
        assert!(
            self.settings
                .insert(name, Setting { default, get, set })
                .is_none(),
            "duplicate console setting: {name}"
        );
    }
}

pub(crate) fn value(world: &World, name: &str) -> Option<f32> {
    let get = world.resource::<ConsoleRegistry>().settings.get(name)?.get;
    Some(get(world))
}

pub(crate) fn execute(command: &str, world: &mut World) -> String {
    let words: Vec<_> = command.split_whitespace().collect();
    let Some((name, args)) = words.split_first() else {
        return String::new();
    };
    let handler = world
        .resource::<ConsoleRegistry>()
        .commands
        .get(name)
        .map(|command| command.handler);
    match handler {
        Some(handler) => handler(args, world),
        None => "Unknown command. Type help for commands.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct FeatureCounter(u32);

    fn increment(_: &[&str], world: &mut World) -> String {
        world.resource_mut::<FeatureCounter>().0 += 1;
        "updated".into()
    }

    #[test]
    fn feature_command_accesses_its_own_resource() {
        let mut world = World::new();
        let mut registry = ConsoleRegistry::default();
        registry.command("increment", "increment", increment);
        world.insert_resource(registry);
        world.init_resource::<FeatureCounter>();
        assert_eq!(execute("increment", &mut world), "updated");
        assert_eq!(world.resource::<FeatureCounter>().0, 1);
    }

    #[test]
    fn registered_tuning_is_validated_and_reset() {
        let mut app = App::new();
        app.add_plugins((
            civic_game::MovementPlugin,
            ConsolePlugin,
            crate::animation::ServerAnimationPlugin,
            crate::movement::ServerMovementPlugin,
        ));
        let world = app.world_mut();
        world.resource_mut::<ConsoleState>().debug = false;
        assert!(execute("set run.speed 9", world).contains("required"));
        execute("debug civic", world);
        for input in ["NaN", "inf", "0", "31", "bad"] {
            execute(&format!("set run.speed {input}"), world);
            assert_eq!(value(world, "run.speed"), Some(6.0));
        }
        execute("set run.speed 8", world);
        execute("set run.reference 4", world);
        assert_eq!(value(world, "run.speed"), Some(8.0));
        assert_eq!(value(world, "run.reference"), Some(4.0));
        world
            .resource_mut::<crate::animation::AnimationSettings>()
            .walk_reference = 5.0;
        assert!(execute("status", world).contains("walk.reference 5.00"));
        execute("reset", world);
        assert_eq!(value(world, "run.speed"), Some(6.0));
        assert_eq!(value(world, "run.reference"), Some(6.0));
        assert_eq!(
            world
                .resource::<crate::animation::AnimationSettings>()
                .walk_reference,
            2.0
        );
    }
}
