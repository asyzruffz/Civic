mod actions;
mod map;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use actions::activate;
pub(crate) use actions::{Choice, MapSelection};
pub(crate) use map::{Places, map, people};

use crate::{
    flow::Screen,
    panels::{self, PanelSystems},
};
use bevy::prelude::*;

pub(crate) struct AtlasPlugin;

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        panels::install(app);
        app.init_resource::<MapSelection>()
            .add_observer(actions::activate)
            .add_systems(
                Update,
                actions::clear_closed.in_set(PanelSystems::Selection),
            )
            .add_systems(Update, map::arrival.in_set(PanelSystems::Arrival))
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut selection: ResMut<MapSelection>| {
                    *selection = MapSelection::default();
                },
            );
    }
}
