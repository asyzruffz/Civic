//! Composable Civic UI components for Bevy.
use bevy::prelude::*;
use bevy::ui::UiSystems;

mod foundation;
mod widgets;

pub use foundation::*;
pub use widgets::*;

/// Installs the shared component update systems.
pub struct CivicUiPlugin;

impl Plugin for CivicUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                widgets::sync_checks,
                widgets::sync_character_dialogue,
                widgets::sync_continue,
                widgets::sync_buttons,
                widgets::sync_widgets,
                widgets::sync_navigation,
                widgets::sync_tables,
                widgets::sync_text_links,
                widgets::animate_spinners,
                widgets::close_modal_on_escape,
                widgets::sync_dialogs,
            ),
        );
        app.add_systems(
            PostUpdate,
            widgets::constrain_tooltips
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
