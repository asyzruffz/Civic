mod board;
mod briefing;
mod controls;
mod desk;
mod hud;
mod layout;
mod loadout;
mod paths;
mod quests;
#[cfg(test)]
mod tests;
mod view;
mod wardrobe;
mod workspace;

use crate::{console::ConsoleToggle, flow::Screen, input::ControlSystems};
use bevy::prelude::*;
use civic_game::GameData;
use controls::{activate, cleanup, keyboard, open_board, open_visit, receive};
use desk::Desk;

pub(crate) use controls::{OpenBoard, OpenVisit};

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        let Some(data) = app.world().get_resource::<GameData>() else {
            return;
        };
        app.insert_resource(Desk::new(data))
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
                    wardrobe::dress_player,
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
