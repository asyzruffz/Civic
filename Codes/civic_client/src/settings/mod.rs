mod controls;
mod dialog;
mod input;
mod menu_state;
mod pages;
mod preferences;
mod storage;
#[cfg(test)]
mod tests;

use bevy::{input::InputSystems, ui::UiSystems};
pub(crate) use input::open;
pub(crate) use menu_state::{SettingsBackInput, SettingsMenu};
pub(crate) use storage::GameSettings;

use crate::{console::ConsoleToggle, input::ControlSystems};
use bevy::prelude::*;
use dialog::*;
use input::*;
use menu_state::*;
use pages::*;

pub(crate) struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let storage = storage::SettingsStorage::default();
        let settings = storage.load();
        app.insert_resource(settings.controls.clone())
            .insert_resource(settings)
            .insert_resource(storage)
            .init_resource::<SettingsMenu>()
            .init_resource::<controls::RebindState>()
            .add_systems(Startup, setup)
            .add_systems(Update, (preferences::update, preferences::apply).chain())
            .add_systems(
                PreUpdate,
                (close_on_back, controls::capture, block_input)
                    .chain()
                    .in_set(SettingsBackInput)
                    .after(InputSystems)
                    .before(ConsoleToggle)
                    .in_set(ControlSystems::UpdateBlocking),
            )
            .add_systems(Update, (sync_dialog, sync_pages, controls::sync))
            .add_systems(
                PostUpdate,
                controls::reveal_focused_binding.after(UiSystems::Layout),
            );
    }
}
