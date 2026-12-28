mod dialogue;
mod dialogue_state;
mod doors;
mod request;
#[cfg(test)]
mod tests;

pub(crate) use dialogue_state::PendingInteraction;

use crate::{flow::Screen, input::ControlSystems};
use bevy::prelude::*;
use dialogue::*;
use dialogue_state::*;
use request::*;

pub(crate) struct InteractionPlugin;

impl Plugin for InteractionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            block_input.in_set(ControlSystems::UpdateBlocking),
        )
        .init_resource::<PendingInteraction>()
        .add_systems(OnExit(Screen::Gameplay), clear_pending)
        .add_systems(
            Update,
            (
                interact,
                receive_interaction,
                keyboard_continue,
                doors::prompt,
            )
                .run_if(is_gameplay),
        );
    }
}
