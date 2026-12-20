mod input;
mod interface;
mod requests;
mod view;

pub(crate) use interface::ConsoleToggle;

use crate::console::interface::{Console, ConsoleInput, ConsoleOutput, ConsoleRoot};
use crate::{flow::Screen, input::ControlSystems};

use bevy::prelude::*;
use input::*;
use requests::*;

pub(crate) struct ConsolePlugin;

impl Plugin for ConsolePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Console>()
            .add_systems(Startup, view::setup)
            .add_systems(OnEnter(Screen::Sandbox), initialize)
            .add_systems(
                PreUpdate,
                toggle
                    .in_set(ConsoleToggle)
                    .after(bevy::input::InputSystems)
                    .in_set(ControlSystems::UpdateBlocking),
            )
            .add_systems(Update, (view::sync, receive_replies))
            .add_systems(PostUpdate, submit.after(bevy::text::EditableTextSystems))
            .add_systems(
                PostUpdate,
                view::fit_output.after(bevy::ui::UiSystems::Layout),
            );
    }
}
