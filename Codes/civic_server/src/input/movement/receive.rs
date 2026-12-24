//! Validation, retention, and expiry of movement input.

use super::*;
use bevy::prelude::*;
use civic_protocol::MovementInput;
use lightyear::prelude::{Connected, MessageReceiver, server::ClientOf};
use state::MovementInputState;

type ConnectedClient = (With<ClientOf>, With<Connected>);

pub(super) fn receive_input(
    mut state: ResMut<MovementInputState>,
    mut clients: Query<(Entity, &mut MessageReceiver<MovementInput>), ConnectedClient>,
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
