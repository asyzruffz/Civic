//! Keep page navigation in step with authoritative assignment changes.
use super::{Page, PanelNavigation};
use crate::session::{AssignmentChanged, GameplayState};
use bevy::prelude::*;

pub(super) fn assignment_changed(
    event: On<AssignmentChanged>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut state: ResMut<GameplayState>,
) {
    if event.started || event.moved {
        panel_navigation.close();
        state.error = None;
    } else if event.ended && panel_navigation.page == Page::Field {
        panel_navigation.navigate(Page::Journal);
        state.error = None;
    } else if event.ended && panel_navigation.page == Page::Skills {
        panel_navigation.navigate(Page::Skills);
        state.error = None;
    }
}
