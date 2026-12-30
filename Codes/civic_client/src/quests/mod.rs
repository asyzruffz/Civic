mod actions;
mod briefing;
mod journal;
#[cfg(test)]
mod tests;
mod tracking;

pub(crate) use actions::Choice;
#[cfg(test)]
pub(crate) use actions::activate;
pub(crate) use briefing::brief;
pub(crate) use journal::journal;
pub(crate) use tracking::Tracking;

use crate::{flow::Screen, panels};
use bevy::prelude::*;

pub(crate) struct QuestsPlugin;

impl Plugin for QuestsPlugin {
    fn build(&self, app: &mut App) {
        panels::install(app);
        app.init_resource::<Tracking>()
            .add_observer(actions::activate)
            .add_observer(actions::assignment_changed)
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut tracking: ResMut<Tracking>| *tracking = Tracking::default(),
            );
    }
}
