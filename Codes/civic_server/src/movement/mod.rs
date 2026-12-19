//! Server-side movement presentation state and tuning.

use bevy::prelude::*;
use lightyear::prelude::{Connected, MessageSender, server::ClientOf};

use civic_game::{Character, MovementResolution, MovementSettings, Position, RunIntent, Velocity};
use civic_protocol::{CharacterState, MovementChannel, NetworkEntityId};

use crate::console::ConsoleRegistry;

pub(crate) struct ServerMovementPlugin;

impl Plugin for ServerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::console::ConsoleRegistry>();
        register_console(
            &mut app
                .world_mut()
                .resource_mut::<crate::console::ConsoleRegistry>(),
        );
        app.add_systems(FixedUpdate, publish_state.after(MovementResolution));
    }
}

fn publish_state(
    player: Query<(&Position, &Velocity, &RunIntent), With<Character>>,
    mut clients: Query<&mut MessageSender<CharacterState>, (With<ClientOf>, With<Connected>)>,
) {
    let Ok((position, velocity, run)) = player.single() else {
        return;
    };
    let Ok(mut sender) = clients.single_mut() else {
        return;
    };
    sender.send::<MovementChannel>(CharacterState {
        entity: NetworkEntityId(1),
        position: position.0.to_array(),
        velocity: velocity.0.to_array(),
        running: run.0,
    });
}

fn register_console(registry: &mut ConsoleRegistry) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use civic_game::MoveIntent;
    use std::time::Duration;

    #[test]
    fn console_speed_updates_authoritative_movement() {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins((
                civic_game::MovementPlugin,
                crate::console::ServerConsolePlugin,
            ));
        register_console(
            &mut app
                .world_mut()
                .resource_mut::<crate::console::ConsoleRegistry>(),
        );
        app.world_mut()
            .resource_mut::<crate::console::ConsoleState>()
            .debug = true;
        crate::console::execute("set walk.speed 8", app.world_mut());
        let player = app.world_mut().spawn((Character, MoveIntent(Vec2::X))).id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));
        app.world_mut().run_schedule(FixedUpdate);
        assert!((app.world().get::<Velocity>(player).unwrap().0.x - 8.0).abs() < 0.001);
    }

    #[test]
    fn direct_speed_changes_remain_authoritative_and_visible_in_console() {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins((
                civic_game::MovementPlugin,
                crate::console::ServerConsolePlugin,
            ));
        register_console(&mut app.world_mut().resource_mut::<ConsoleRegistry>());
        app.world_mut()
            .resource_mut::<MovementSettings>()
            .walk_speed = 7.0;
        let player = app.world_mut().spawn((Character, MoveIntent(Vec2::X))).id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));
        app.world_mut().run_schedule(FixedUpdate);
        assert!((app.world().get::<Velocity>(player).unwrap().0.x - 7.0).abs() < 0.001);
        assert!(crate::console::execute("status", app.world_mut()).contains("walk.speed 7.00"));
    }
}
