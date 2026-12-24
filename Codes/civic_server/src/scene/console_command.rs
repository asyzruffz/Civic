use super::SceneEdits;
use crate::console::{ConsoleRegistry, ConsoleState};
use bevy::{prelude::Vec3, prelude::World};

pub(super) fn register(registry: &mut ConsoleRegistry) {
    registry.command(
        "scene",
        "scene <add|replace|remove|cancel|status> ... (debug)",
        execute,
    );
}

fn execute(args: &[&str], world: &mut World) -> String {
    use civic_game::Placement;
    if !world.resource::<ConsoleState>().debug {
        return "Debug mode required. Enter debug civic to toggle it.".into();
    }
    match args {
        [operation @ ("add" | "replace"), slot, key, x, y, z, tail @ ..] if tail.len() <= 1 => {
            let (Ok(x), Ok(y), Ok(z)) = (x.parse::<f32>(), y.parse::<f32>(), z.parse::<f32>()) else {
                return "Expected finite XYZ coordinates.".into();
            };
            if ![x, y, z].iter().all(|v| v.is_finite()) {
                return "Expected finite XYZ coordinates.".into();
            }
            let seed = match tail {
                [] => None,
                [value] => match value.parse::<u64>() {
                    Ok(seed) => Some(seed),
                    Err(_) => return "Expected an unsigned seed.".into(),
                },
                _ => unreachable!(),
            };
            let pose = Placement { translation: Vec3::new(x, y, z), ..Default::default() };
            let mut edits = world.resource_mut::<SceneEdits>();
            let id = match (*operation, seed) {
                ("add", Some(seed)) => edits.place_seeded(*slot, *key, pose, seed),
                ("replace", Some(seed)) => edits.replace_seeded(*slot, *key, pose, seed),
                ("add", None) => edits.place(*slot, *key, pose),
                _ => edits.replace(*slot, *key, pose),
            };
            format!("Scene edit {id} queued.")
        }
        ["remove", slot] => {
            let id = world.resource_mut::<SceneEdits>().remove(*slot);
            format!("Scene edit {id} queued.")
        }
        ["cancel", id] => match id.parse() {
            Ok(target) => {
                let id = world.resource_mut::<SceneEdits>().cancel(target);
                format!("Scene edit {id} queued.")
            }
            Err(_) => "Expected a scene edit ticket.".into(),
        },
        ["status", id] => match id.parse() {
            Ok(id) => format!("Scene edit {id}: {:?}", world.resource::<SceneEdits>().status(id)),
            Err(_) => "Expected a scene edit ticket.".into(),
        },
        _ => "Usage: scene add|replace <slot> <key> <x> <y> <z> [seed] | scene remove <slot> | scene cancel|status <ticket>".into(),
    }
}
