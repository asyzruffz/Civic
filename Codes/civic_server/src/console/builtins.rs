use super::{ConsoleRegistry, ConsoleState};
use bevy::prelude::World;

pub(super) fn register(registry: &mut ConsoleRegistry) {
    registry.command("help", "help", help);
    registry.command("status", "status", status);
    registry.command("debug", "debug civic", debug);
    registry.command("set", "set <name> <value>", set);
    registry.command("reset", "reset (debug)", reset);
}

fn help(args: &[&str], world: &mut World) -> String {
    if !args.is_empty() {
        return "Usage: help".into();
    }
    let registry = world.resource::<ConsoleRegistry>();
    let commands = registry
        .commands
        .values()
        .map(|command| command.usage)
        .collect::<Vec<_>>()
        .join(" | ");
    let settings = registry
        .settings
        .keys()
        .copied()
        .collect::<Vec<_>>()
        .join(" | ");
    format!("{commands} | settings: {settings}")
}

fn status(args: &[&str], world: &mut World) -> String {
    if !args.is_empty() {
        return "Usage: status".into();
    }
    let mut output = format!(
        "Debug: {}",
        if world.resource::<ConsoleState>().debug {
            "on"
        } else {
            "off"
        }
    );
    let settings: Vec<_> = world
        .resource::<ConsoleRegistry>()
        .settings
        .iter()
        .map(|(name, setting)| (*name, setting.get))
        .collect();
    for (name, get) in settings {
        let value = get(world);
        output.push_str(&format!(" | {name} {value:.2}"));
    }
    output
}

fn debug(args: &[&str], world: &mut World) -> String {
    if args != ["civic"] {
        return "Unknown command. Type help for commands.".into();
    }
    let mut state = world.resource_mut::<ConsoleState>();
    state.debug = !state.debug;
    format!("Debug mode {}.", if state.debug { "on" } else { "off" })
}

fn set(args: &[&str], world: &mut World) -> String {
    if !world.resource::<ConsoleState>().debug {
        return "Debug mode required. Enter debug civic to toggle it.".into();
    }
    let [name, value] = args else {
        return "Usage: set <name> <value>".into();
    };
    let Ok(value) = value.parse::<f32>() else {
        return "Expected a number between 0.1 and 30.".into();
    };
    if !value.is_finite() || !(0.1..=30.0).contains(&value) {
        return "Expected a number between 0.1 and 30.".into();
    }
    let Some(set) = world
        .resource::<ConsoleRegistry>()
        .settings
        .get(*name)
        .map(|setting| setting.set)
    else {
        return "Unknown setting. Type help for commands.".into();
    };
    set(world, value);
    format!("{name} = {value:.2}")
}

fn reset(args: &[&str], world: &mut World) -> String {
    if !world.resource::<ConsoleState>().debug {
        return "Debug mode required. Enter debug civic to toggle it.".into();
    }
    if !args.is_empty() {
        return "Usage: reset".into();
    }
    let settings: Vec<_> = world
        .resource::<ConsoleRegistry>()
        .settings
        .values()
        .copied()
        .collect();
    for setting in settings {
        (setting.set)(world, setting.default);
    }
    "Movement and animation values reset.".into()
}
