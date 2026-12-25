//! Client connection and server process lifecycle.

use super::state::Session;
use crate::character::LocallyControlled;
use bevy::prelude::*;
use civic_game::{Facing, MoveIntent, Position, RunIntent, Velocity};
use civic_protocol::{CharacterState, MovementChannel, MovementInput};
use lightyear::prelude::{Connected, MessageReceiver, MessageSender};

pub(super) fn receive_state(
    mut session: ResMut<Session>,
    mut receivers: Query<&mut MessageReceiver<CharacterState>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut receiver) = receivers.get_mut(link) else {
        return;
    };
    for state in receiver.receive() {
        session.latest = Some(state);
        session.ready = true;
    }
}

pub(super) fn apply_state(
    session: Res<Session>,
    mut player: Query<
        (&mut Position, &mut Velocity, &mut Facing, &mut RunIntent),
        With<LocallyControlled>,
    >,
) {
    let Some(state) = session.latest else { return };
    let Ok((mut position, mut velocity, mut facing, mut run)) = player.single_mut() else {
        return;
    };
    position.0 = Vec3::from_array(state.position);
    velocity.0 = Vec3::from_array(state.velocity);
    facing.0 = Vec3::from_array(state.facing);
    run.0 = state.running;
}

pub(super) fn send_input(
    mut session: ResMut<Session>,
    player: Query<(&MoveIntent, &RunIntent), With<LocallyControlled>>,
    mut senders: Query<&mut MessageSender<MovementInput>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut sender) = senders.get_mut(link) else {
        return;
    };
    let (direction, run) = player
        .single()
        .map_or((Vec3::ZERO, false), |(direction, run)| (direction.0, run.0));
    session.sequence = session.sequence.saturating_add(1);
    sender.send::<MovementChannel>(MovementInput {
        sequence: session.sequence,
        direction: direction.to_array(),
        run,
    });
}
