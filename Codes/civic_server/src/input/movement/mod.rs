//! Validation, retention, and expiry of movement input.

mod state;

use bevy::prelude::*;
use civic_game::{Character, MoveIntent, MovementResolution, RunIntent};
use civic_protocol::MovementInput;
use lightyear::prelude::{Connected, MessageReceiver, server::ClientOf};
use state::MovementInputState;
use std::time::Duration;

const INPUT_TIMEOUT: Duration = Duration::from_millis(500);

pub(super) struct MovementInputPlugin;

impl Plugin for MovementInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MovementInputState>()
            .add_systems(Update, receive_input)
            .add_systems(FixedUpdate, apply_input.before(MovementResolution));
    }
}

fn receive_input(
    mut state: ResMut<MovementInputState>,
    mut clients: Query<
        (Entity, &mut MessageReceiver<MovementInput>),
        (With<ClientOf>, With<Connected>),
    >,
) {
    let Ok((client, mut receiver)) = clients.single_mut() else {
        *state = MovementInputState::default();
        return;
    };
    if state.client != Some(client) {
        *state = MovementInputState {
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
    mut state: ResMut<MovementInputState>,
    clients: Query<Entity, (With<ClientOf>, With<Connected>)>,
    mut player: Query<(&mut MoveIntent, &mut RunIntent), With<Character>>,
) {
    let Ok((mut direction, mut run)) = player.single_mut() else {
        return;
    };
    if clients.single().ok() != state.client {
        *state = MovementInputState::default();
    }
    state.age += time.delta();
    if state.age >= INPUT_TIMEOUT {
        state.direction = Vec2::ZERO;
        state.run = false;
    }
    direction.0 = state.direction;
    run.0 = state.run;
}
