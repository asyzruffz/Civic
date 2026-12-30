//! Actions for choosing a map location and setting a waypoint.
use crate::{
    input::GameplayInputBlocked,
    interaction::PendingInteraction,
    panels::{Page, PanelNavigation},
    quests::Tracking,
    session::GameplayState,
};
use bevy::{prelude::*, ui_widgets::Activate};

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Place(Entity),
    TrackPlace(Option<Entity>),
}

#[derive(Resource, Default)]
pub(crate) struct MapSelection(pub(super) Option<Entity>);

pub(crate) fn activate(
    event: On<Activate>,
    choices: Query<&Choice>,
    mut state: ResMut<GameplayState>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut selection: ResMut<MapSelection>,
    tracking: Option<ResMut<Tracking>>,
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
        Choice::Place(place) => selection.0 = Some(place),
        Choice::TrackPlace(place) => {
            if let Some(mut tracking) = tracking {
                tracking.track_place(place);
                panel_navigation.close();
            }
        }
    }
}

pub(super) fn clear_closed(
    panel_navigation: Option<Res<PanelNavigation>>,
    mut selection: ResMut<MapSelection>,
) {
    if selection.0.is_some() && panel_navigation.is_none_or(|d| d.page != Page::Map) {
        selection.0 = None;
    }
}
