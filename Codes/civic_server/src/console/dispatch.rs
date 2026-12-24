use super::ConsoleRegistry;
use bevy::prelude::World;

#[cfg(test)]
pub(super) fn value(world: &World, name: &str) -> Option<f32> {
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
