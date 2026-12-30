mod atlas;
mod bag;
mod board;
mod briefing;
mod controls;
mod desk;
mod drag;
mod field;
mod guidance;
mod hud;
mod layout;
mod loadout;
mod navigation;
mod paths;
mod placement;
mod props;
mod quests;
mod review;
mod slots;
mod station;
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
            .add_observer(drag::begin)
            .add_observer(drag::follow)
            .add_observer(drag::enter)
            .add_observer(drag::leave)
            .add_observer(drag::drop_item)
            .add_observer(drag::finish)
            .add_observer(drag::cancel)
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
                    atlas::arrival,
                    layout::render,
                    drag::hover_counts,
                    hud::spawn_markers,
                    hud::track,
                    hud::accessibility,
                    layout::pause_clock,
                    layout::countdown,
                    layout::reveal_control,
                )
                    .chain()
                    .run_if(in_state(Screen::Gameplay)),
            );
    }
}
