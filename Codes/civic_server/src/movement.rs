//! Server-side movement input validation and expiry.

use bevy::prelude::*;
use civic_game::{Character, MoveIntent, MovementResolution, Position, RunIntent, Velocity};
use civic_protocol::{CharacterState, MovementChannel, MovementInput, NetworkEntityId};
use lightyear::prelude::{Connected, MessageReceiver, MessageSender, server::ClientOf};
use std::time::Duration;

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

#[cfg(test)]
mod tests {
    use super::*;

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
