//! Composable Civic UI components for Bevy.
use bevy::prelude::*;
use bevy::ui::UiSystems;

pub mod career;
mod foundation;
mod gameplay;
mod interaction;
mod widgets;

pub use foundation::*;
pub use gameplay::*;
pub use interaction::*;
pub use widgets::*;

/// Installs the shared component update systems.
pub struct CivicUiPlugin;

impl Plugin for CivicUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                widgets::sync_buttons,
                widgets::sync_checks,
                widgets::sync_confirmation_modal,
                widgets::sync_dialogs,
                widgets::sync_navigation,
                widgets::sync_radio_options,
                widgets::sync_sliders,
                widgets::sync_spinners,
                widgets::sync_switches,
                widgets::sync_tables,
                widgets::sync_text_links,
                interaction::sync_character_dialogue,
                interaction::sync_dialogue_buttons,
            ),
        );
        app.add_systems(
            PostUpdate,
            (
                widgets::constrain_tooltips,
                widgets::sync_scrollbar_visibility,
            )
                .after(UiSystems::Layout)
                .before(UiSystems::PostLayout),
        );
        app.add_systems(
            Update,
            (
                widgets::cleanup_tooltips,
                widgets::prepare_tooltips,
                widgets::sync_tooltips,
            )
                .chain(),
        );
    }
}
