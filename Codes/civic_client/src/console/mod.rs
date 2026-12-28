mod input;
mod interface;
mod requests;
#[cfg(test)]
mod tests;
mod view;

use bevy::{input::InputSystems, text::EditableTextSystems, ui::UiSystems};
pub(crate) use interface::ConsoleToggle;

use crate::{
    console::interface::{Console, ConsoleInput, ConsoleOutput, ConsoleRoot},
    flow::Screen,
    input::ControlSystems,
};
use bevy::prelude::*;
use input::*;
use requests::*;

pub(crate) struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Console>()
            .add_systems(Startup, view::setup)
            .add_systems(OnEnter(Screen::Gameplay), initialize)
            .add_systems(
                PreUpdate,
                toggle
                    .in_set(ConsoleToggle)
                    .after(InputSystems)
                    .in_set(ControlSystems::UpdateBlocking),
            )
            .add_systems(
                Update,
                (
                    view::sync_visibility,
                    (receive_replies, view::sync_output).chain(),
                ),
            )
            .add_systems(PostUpdate, submit.after(EditableTextSystems))
            .add_systems(PostUpdate, view::fit_output.after(UiSystems::Layout));
    }
}
