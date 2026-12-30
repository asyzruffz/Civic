//! Quest tracking actions from the journal and destination links.
use super::Tracking;
use crate::{
    input::GameplayInputBlocked,
    interaction::PendingInteraction,
    panels::PanelNavigation,
    session::{AssignmentChanged, GameplayState},
};
use bevy::{prelude::*, ui_widgets::Activate};
use civic_game::{Profession, Story};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Track(Story),
    Guide(Profession),
}

pub(crate) fn activate(
    event: On<Activate>,
    choices: Query<&Choice>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut state: ResMut<GameplayState>,
    mut tracking: ResMut<Tracking>,
    blocked: Option<Res<GameplayInputBlocked>>,
    interaction: Option<Res<PendingInteraction>>,
) {
    let Ok(&choice) = choices.get(event.entity) else {
        return;
    };
    if state.pending.is_some()
        || (!panel_navigation.open()
            && (blocked.is_some_and(|b| b.is_blocked())
                || interaction.is_some_and(|i| i.0.is_some())))
    {
        return;
    }
    state.error = None;
    match choice {
        Choice::Track(story) => tracking.toggle(story),
        Choice::Guide(role) => {
            tracking.guide_to(role);
            panel_navigation.close();
        }
    }
}

pub(super) fn assignment_changed(event: On<AssignmentChanged>, mut tracking: ResMut<Tracking>) {
    if event.started || event.moved {
        tracking.clear_waypoint();
    }
}
