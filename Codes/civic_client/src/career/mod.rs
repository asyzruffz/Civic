mod board;
mod loadout;
mod paths;
mod selection;
#[cfg(test)]
mod tests;
mod view;
mod visits;
mod wardrobe;

pub(crate) use board::show as board;
pub(crate) use loadout::show as loadout;
pub(crate) use paths::show as paths;
#[cfg(test)]
pub(crate) use selection::activate;
pub(crate) use selection::{Browse, Choice};
pub(crate) use view::CareerView;
pub(crate) use visits::{OpenBoard, OpenVisit};
#[cfg(test)]
pub(crate) use visits::{open_board, open_visit};

use crate::{
    assets::ClientAssets,
    flow::Screen,
    panels::{self, PanelSystems},
    session::GameplayState,
};
use bevy::prelude::*;

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        panels::install(app);
        if !app.world().contains_resource::<Browse>()
            && let Some(data) = app.world().get_resource::<civic_game::GameData>()
        {
            app.insert_resource(Browse::new(data));
        }
        app.add_observer(visits::open_board)
            .add_observer(visits::open_visit)
            .add_observer(selection::activate)
            .add_observer(selection::assignment_changed)
            .add_systems(
                Update,
                selection::clear_closed.in_set(PanelSystems::Selection),
            )
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut browse: ResMut<Browse>, data: Res<civic_game::GameData>| {
                    *browse = Browse::new(&data)
                },
            )
            .add_systems(
                Update,
                wardrobe::dress_player
                    .run_if(resource_exists::<ClientAssets>)
                    .run_if(resource_exists::<GameplayState>)
                    .in_set(PanelSystems::Wardrobe),
            );
    }
}
