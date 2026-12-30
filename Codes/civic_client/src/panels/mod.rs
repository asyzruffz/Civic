//! Shared panel contracts. Feature plugins use these without importing the page router.
mod control;
mod modal;
mod panel_navigation;
#[cfg(test)]
mod tests;
mod transitions;
mod view;

pub(crate) use control::{Control, PanelRoot};
pub(crate) use modal::modal;
pub(crate) use panel_navigation::{Page, PanelNavigation};
pub(crate) use view::View;

use crate::{
    flow::Screen,
    session::{self, GameplayReplies},
};
use bevy::prelude::*;

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) enum PanelSystems {
    Wardrobe,
    Guidance,
    Props,
    Arrival,
    Selection,
    Render,
    Hover,
    Hud,
}

/// Shared session snapshot and ordering for gameplay features.
pub(crate) struct PanelsPlugin;

impl Plugin for PanelsPlugin {
    fn build(&self, app: &mut App) {
        session::install_gameplay(app);
        app.init_resource::<PanelNavigation>();
        use PanelSystems::*;
        app.configure_sets(
            Update,
            (
                GameplayReplies,
                Wardrobe,
                Guidance,
                Props,
                Arrival,
                Selection,
                Render,
                Hover,
                Hud,
            )
                .chain()
                .run_if(in_state(Screen::Gameplay)),
        )
        .add_observer(transitions::assignment_changed)
        .add_systems(OnExit(Screen::Gameplay), reset);
    }
}

pub(crate) fn reset(mut panel_navigation: Option<ResMut<PanelNavigation>>) {
    if let Some(panel_navigation) = &mut panel_navigation {
        **panel_navigation = PanelNavigation::default();
    }
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<PanelsPlugin>() {
        app.add_plugins(PanelsPlugin);
    }
}
