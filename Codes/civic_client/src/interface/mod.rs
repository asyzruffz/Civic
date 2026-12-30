//! Route gameplay panels and present the shared HUD.
mod controls;
#[cfg(test)]
pub(crate) mod fixtures;
mod hud;
mod layout;
mod navigation;
mod review;
#[cfg(test)]
mod tests;

use crate::{
    console::ConsoleToggle,
    flow::Screen,
    input::ControlSystems,
    panels::{self, PanelSystems},
};
use bevy::prelude::*;
use review::{ReviewState, assignment_changed};

pub(crate) struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        panels::install(app);
        use PanelSystems::*;
        app.init_resource::<ReviewState>()
            .add_observer(controls::activate)
            .add_observer(assignment_changed)
            .add_systems(OnExit(Screen::Gameplay), controls::cleanup)
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut review: ResMut<ReviewState>| *review = ReviewState::default(),
            )
            .add_systems(
                PreUpdate,
                controls::keyboard
                    .after(ConsoleToggle)
                    .in_set(ControlSystems::UpdateBlocking)
                    .run_if(in_state(Screen::Gameplay)),
            )
            .add_systems(Update, layout::render.in_set(Render))
            .add_systems(
                Update,
                (
                    hud::spawn_markers,
                    hud::track,
                    hud::accessibility,
                    layout::pause_clock,
                    layout::countdown,
                    layout::reveal_control,
                )
                    .chain()
                    .in_set(Hud),
            );
    }
}
