//! Gameplay command console.

use crate::character::AnimationSpeedSettings;
use crate::console::interface::Console;
use crate::{flow::Screen, session::Session};
use bevy::prelude::*;
use civic_protocol::{SessionOperation, SessionResult};

pub(super) fn initialize(mut console: ResMut<Console>, mut session: ResMut<Session>) {
    console.pending.clear();
    let id = session.request(SessionOperation::Console("status".into()));
    console.pending.push((id, None));
}

pub(super) fn receive_replies(
    screen: Res<State<Screen>>,
    mut session: ResMut<Session>,
    mut console: ResMut<Console>,
    mut animation: ResMut<AnimationSpeedSettings>,
) {
    if !screen.get().is_gameplay() {
        console.pending.clear();
        return;
    }
    let pending = std::mem::take(&mut console.pending);
    for (id, command) in pending {
        let Some(reply) = session.take_reply(id) else {
            console.pending.push((id, command));
            continue;
        };
        if let SessionResult::Console {
            output,
            walk_reference,
            run_reference,
        } = reply.result
        {
            animation.walk_reference = walk_reference;
            animation.run_reference = run_reference;
            if let Some(command) = command {
                console.output = format!("> {command}\n{output}");
            }
        }
    }
}
