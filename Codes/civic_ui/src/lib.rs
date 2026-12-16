//! Composable Civic UI components for Bevy.
use bevy::prelude::*;
use bevy::ui::UiSystems;

mod basic;
mod dialog;
mod foundation;
mod text_link;
mod widgets;

pub use basic::*;
pub use dialog::{DialogInitialFocus, DialogState, dialog, dialog_panel};
pub use foundation::*;
pub use text_link::*;
pub use widgets::*;

/// Installs the shared component update systems.
pub struct CivicUiPlugin;

impl Plugin for CivicUiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                basic::update_buttons,
                basic::update_checks,
                text_link::update_text_links,
                widgets::sync_character_dialogue,
                widgets::sync_continue,
                widgets::sync_widgets,
                widgets::sync_navigation,
                widgets::sync_tables,
                widgets::animate_spinners,
                widgets::close_modal_on_escape,
                dialog::sync_dialogs,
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
                widgets::update_tooltips,
            )
                .chain(),
        );
    }
}
