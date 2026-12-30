//! Apply server replies and notify features of changes.
use super::{AssignmentChanged, GameplayState, StorageGranted};
use crate::session::Session;
use bevy::prelude::*;
use civic_game::{CareerAction, now_seconds};
use civic_protocol::SessionResult;

pub(super) fn receive(
    mut commands: Commands,
    mut state: ResMut<GameplayState>,
    mut session: ResMut<Session>,
) {
    if let Some(id) = state.pending {
        let Some(reply) = session.take_reply(id) else {
            return;
        };
        state.pending = None;
        match reply.result {
            SessionResult::Storage { key, career } => {
                commands.trigger(StorageGranted {
                    id,
                    key,
                    position: session.position(),
                    career,
                });
            }
            SessionResult::Career(career) => {
                let started = state.career.job.is_none() && career.job.is_some();
                let ended = state.career.job.is_some() && career.job.is_none();
                let moved = state
                    .career
                    .job
                    .as_ref()
                    .zip(career.job.as_ref())
                    .is_some_and(|(a, b)| a.done != b.done || (b.turns == 0 && a.turns > 0));
                state.career = *career;
                if started || moved || ended {
                    commands.trigger(AssignmentChanged {
                        started,
                        moved,
                        ended,
                    });
                }
            }
            SessionResult::Rejected(message) => state.error = Some(message),
            _ => {}
        }
    }
    if state
        .career
        .job
        .as_ref()
        .is_some_and(|job| now_seconds() >= job.deadline)
    {
        state.submit(&mut session, CareerAction::View);
    }
}
