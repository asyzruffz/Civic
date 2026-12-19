//! Server-side movement input validation and expiry.

use bevy::prelude::*;
use lightyear::prelude::{Connected, MessageReceiver, MessageSender, server::ClientOf};
use std::time::Duration;

use civic_game::{
    Character, MoveIntent, MovementResolution, MovementSettings, Position, RunIntent, Velocity,
};
use civic_protocol::{CharacterState, MovementChannel, MovementInput, NetworkEntityId};

use crate::console::ConsoleRegistry;

const INPUT_TIMEOUT: Duration = Duration::from_millis(500);

pub(crate) struct ServerMovementPlugin;

#[derive(Resource, Default)]
struct InputState {
    client: Option<Entity>,
    sequence: Option<u64>,
    age: Duration,
    direction: Vec2,
    run: bool,
}

impl InputState {
    fn accept(&mut self, input: MovementInput) {
        if self
            .sequence
            .is_some_and(|previous| input.sequence <= previous)
        {
            return;
        }
        let direction = Vec2::from_array(input.direction);
        if !direction.is_finite() {
            return;
        }
        self.sequence = Some(input.sequence);
        self.age = Duration::ZERO;
        self.direction = direction.clamp_length_max(1.0);
        self.run = input.run;
    }
}

impl Plugin for ServerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<crate::console::ConsoleRegistry>();
        register_console(
            &mut app
                .world_mut()
                .resource_mut::<crate::console::ConsoleRegistry>(),
        );
        app.init_resource::<InputState>()
            .add_systems(Update, receive_input)
            .add_systems(FixedUpdate, apply_input.before(MovementResolution))
            .add_systems(FixedUpdate, publish_state.after(MovementResolution));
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

fn receive_input(
    mut state: ResMut<InputState>,
    mut clients: Query<
        (Entity, &mut MessageReceiver<MovementInput>),
        (With<ClientOf>, With<Connected>),
    >,
) {
    let Ok((client, mut receiver)) = clients.single_mut() else {
        *state = InputState::default();
        return;
    };
    if state.client != Some(client) {
        *state = InputState {
            client: Some(client),
            ..default()
        };
    }
    for input in receiver.receive() {
        state.accept(input);
    }
}

fn apply_input(
    time: Res<Time<Fixed>>,
    mut state: ResMut<InputState>,
    clients: Query<Entity, (With<ClientOf>, With<Connected>)>,
    mut player: Query<(&mut MoveIntent, &mut RunIntent), With<Character>>,
) {
    let Ok((mut direction, mut run)) = player.single_mut() else {
        return;
    };
    if clients.single().ok() != state.client {
        *state = InputState::default();
    }
    state.age += time.delta();
    if state.age >= INPUT_TIMEOUT {
        state.direction = Vec2::ZERO;
        state.run = false;
    }
    direction.0 = state.direction;
    run.0 = state.run;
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

    #[test]
    fn console_speed_updates_authoritative_movement() {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins((civic_game::MovementPlugin, crate::console::ConsolePlugin));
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
            .add_plugins((civic_game::MovementPlugin, crate::console::ConsolePlugin));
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

    #[test]
    fn rejects_stale_and_non_finite_samples_and_clamps_direction() {
        let mut state = InputState::default();
        state.accept(MovementInput {
            sequence: 2,
            direction: [3.0, 0.0],
            run: true,
        });
        assert_eq!(state.direction, Vec2::X);
        assert!(state.run);
        state.accept(MovementInput {
            sequence: 1,
            direction: [0.0, 0.0],
            run: false,
        });
        state.accept(MovementInput {
            sequence: 3,
            direction: [f32::NAN, 0.0],
            run: false,
        });
        assert_eq!(state.direction, Vec2::X);
        assert!(state.run);
        assert_eq!(state.sequence, Some(2));
    }
}
