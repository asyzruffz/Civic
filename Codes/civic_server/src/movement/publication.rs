//! Server-side movement presentation state and tuning.

use bevy::prelude::*;
use civic_game::{Character, Facing, Position, RunIntent, Velocity};
use civic_protocol::{CharacterState, MovementChannel, NetworkEntityId};
use lightyear::prelude::{Connected, MessageSender, server::ClientOf};

pub(super) fn publish_state(
    player: Query<(&Position, &Velocity, &Facing, &RunIntent), With<Character>>,
    mut clients: Query<&mut MessageSender<CharacterState>, (With<ClientOf>, With<Connected>)>,
) {
    let Ok((position, velocity, facing, run)) = player.single() else {
        return;
    };
    let Ok(mut sender) = clients.single_mut() else {
        return;
    };
    sender.send::<MovementChannel>(CharacterState {
        entity: NetworkEntityId(1),
        position: position.0.to_array(),
        velocity: velocity.0.to_array(),
        facing: facing.0.to_array(),
        running: run.0,
    });
}
