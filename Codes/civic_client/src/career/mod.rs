mod board;
mod controls;
mod hud;
mod layout;
mod loadout;
mod paths;
mod quests;
#[cfg(test)]
mod tests;
mod workspace;

use crate::{console::ConsoleToggle, flow::Screen, input::ControlSystems};
use bevy::prelude::*;
use controls::*;

pub(crate) use controls::{OpenBoard, OpenVisit};

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Desk>()
            .add_observer(open_board)
            .add_observer(open_visit)
            .add_observer(activate)
            .add_systems(OnExit(Screen::Sandbox), cleanup)
            .add_systems(
                PreUpdate,
                keyboard
                    .after(ConsoleToggle)
                    .in_set(ControlSystems::UpdateBlocking)
                    .run_if(in_state(Screen::Sandbox)),
            )
            .add_systems(
                Update,
                (
                    receive,
                    layout::render,
                    hud::spawn_markers,
                    hud::track,
                    layout::countdown,
                    layout::reveal_control,
                )
                    .chain()
                    .run_if(in_state(Screen::Sandbox)),
            );
    }
}
