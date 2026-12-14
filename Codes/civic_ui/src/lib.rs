//! Composable Civic UI components for Bevy.
use bevy::prelude::*;

mod basic;
mod foundation;
mod widgets;

pub use basic::*;
pub(crate) use basic::{FocusRing, focus_outline};
pub use foundation::*;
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
                basic::update_focus,
                widgets::sync_widgets,
                widgets::sync_navigation,
                widgets::sync_tables,
                widgets::animate_spinners,
                widgets::close_modal_on_escape,
            ),
        );
    }
}
