mod bag;
mod board;
mod briefing;
mod controls;
mod desk;
mod field;
mod guidance;
mod hud;
mod layout;
mod loadout;
mod paths;
mod props;
mod quests;
#[cfg(test)]
mod tests;
mod utility;
mod view;
mod wardrobe;
mod workspace;

use crate::{console::ConsoleToggle, flow::Screen, input::ControlSystems};
use bevy::prelude::*;
use civic_game::GameData;
use controls::{activate, cleanup, keyboard, open_board, open_visit, receive};
use desk::Desk;

pub(crate) use controls::{OpenBoard, OpenVisit};
pub(crate) use field::WorkFocus;

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        let Some(data) = app.world().get_resource::<GameData>() else {
            return;
        };
        app.insert_resource(Desk::new(data))
            .init_resource::<WorkFocus>()
            .add_systems(
                PreUpdate,
                field::operate
                    .after(ControlSystems::Sample)
                    .before(ControlSystems::Camera)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_observer(open_board)
            .add_observer(open_visit)
            .add_observer(activate)
            .add_systems(OnExit(Screen::Gameplay), cleanup)
            .add_systems(
                PreUpdate,
                keyboard
                    .after(ConsoleToggle)
                    .in_set(ControlSystems::UpdateBlocking)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_systems(
                Update,
                (
                    receive,
                    wardrobe::dress_player,
                    guidance::hint,
                    props::display,
                    layout::render,
                    hud::spawn_markers,
                    hud::track,
                    layout::countdown,
                    layout::reveal_control,
                )
                    .chain()
                    .run_if(in_state(Screen::Gameplay)),
            );
    }
}
