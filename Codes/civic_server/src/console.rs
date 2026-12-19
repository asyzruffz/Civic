use bevy::prelude::Resource;
use civic_game::MovementSettings;

#[derive(Resource)]
pub(crate) struct ConsoleState {
    pub debug: bool,
    pub animation: AnimationSpeedSettings,
}

impl Default for ConsoleState {
    fn default() -> Self {
        Self {
            debug: cfg!(debug_assertions),
            animation: AnimationSpeedSettings::default(),
        }
    }
}

pub(crate) struct AnimationSpeedSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSpeedSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}

/// Debug mode is a session convenience switch, not an authorization boundary.
pub(crate) fn execute(
    command: &str,
    debug: &mut bool,
    movement: &mut MovementSettings,
    animation: &mut AnimationSpeedSettings,
) -> String {
    let words: Vec<_> = command.split_whitespace().collect();
    match words.as_slice() {
        [] => String::new(),
        ["help"] => "help | status | debug civic | set <walk.speed|run.speed|walk.reference|run.reference> <value> | reset (debug)".into(),
        ["status"] => format!("Debug: {} | walk.speed {:.2}, run.speed {:.2}, walk.reference {:.2}, run.reference {:.2}", if *debug { "on" } else { "off" }, movement.walk_speed, movement.run_speed, animation.walk_reference, animation.run_reference),
        ["debug", "civic"] => { *debug = !*debug; format!("Debug mode {}.", if *debug { "on" } else { "off" }) }
        ["set", ..] | ["reset"] if !*debug => "Debug mode required. Enter debug civic to toggle it.".into(),
        ["reset"] => { *movement = MovementSettings::default(); *animation = AnimationSpeedSettings::default(); "Movement and animation values reset.".into() }
        ["set", name, value] => {
            let Ok(value) = value.parse::<f32>() else { return "Expected a number between 0.1 and 30.".into() };
            if !value.is_finite() || !(0.1..=30.0).contains(&value) { return "Expected a number between 0.1 and 30.".into(); }
            let field = match *name {
                "walk.speed" => &mut movement.walk_speed,
                "run.speed" => &mut movement.run_speed,
                "walk.reference" => &mut animation.walk_reference,
                "run.reference" => &mut animation.run_reference,
                _ => return "Unknown setting. Type help for commands.".into(),
            };
            *field = value;
            format!("{name} = {value:.2}")
        }
        _ => "Unknown command. Type help for commands.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_gate_validates_inputs_and_resets_values() {
        let mut enabled = false;
        let mut movement = MovementSettings::default();
        let mut animation = AnimationSpeedSettings::default();
        assert!(
            execute(
                "set run.speed 9",
                &mut enabled,
                &mut movement,
                &mut animation
            )
            .contains("required")
        );
        assert_eq!(movement.run_speed, 6.0);
        execute("debug civic", &mut enabled, &mut movement, &mut animation);
        for value in ["NaN", "inf", "0", "31", "bad"] {
            execute(
                &format!("set run.speed {value}"),
                &mut enabled,
                &mut movement,
                &mut animation,
            );
            assert_eq!(movement.run_speed, 6.0);
        }
        execute(
            "set run.speed 8",
            &mut enabled,
            &mut movement,
            &mut animation,
        );
        execute(
            "set run.reference 4",
            &mut enabled,
            &mut movement,
            &mut animation,
        );
        assert_eq!(movement.run_speed, 8.0);
        assert_eq!(animation.run_reference, 4.0);
        execute("reset", &mut enabled, &mut movement, &mut animation);
        assert_eq!(movement.run_speed, 6.0);
        assert_eq!(animation.run_reference, 6.0);
        execute("debug civic", &mut enabled, &mut movement, &mut animation);
        assert!(!enabled);
    }
}
