mod control;
mod pause_state;
#[cfg(test)]
mod tests;
mod view;

use crate::{console::ConsoleToggle, input::ControlSystems, settings::SettingsBackInput};
use bevy::{input::InputSystems, prelude::*};
use control::*;
use pause_state::*;
use view::*;

pub(crate) struct PauseMenuPlugin;

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseMenu>()
            .add_systems(Startup, setup)
            .add_systems(
                PreUpdate,
                toggle
                    .after(InputSystems)
                    .before(ConsoleToggle)
                    .before(SettingsBackInput)
                    .in_set(ControlSystems::UpdateBlocking),
            )
            .add_systems(Update, sync);
    }
}
