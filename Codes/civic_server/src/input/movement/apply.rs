//! Validation, retention, and expiry of movement input.

use super::*;

use bevy::prelude::*;
use civic_game::{Character, MoveIntent, RunIntent};
use lightyear::prelude::{Connected, server::ClientOf};
use state::MovementInputState;
use std::time::Duration;

pub(super) const INPUT_TIMEOUT: Duration = Duration::from_millis(500);

pub(super) fn apply_input(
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
        state.direction = Vec3::ZERO;
        state.run = false;
    }
    direction.0 = state.direction;
    run.0 = state.run;
}
