use super::review::ReviewState;
use crate::{
    career::Browse,
    input::{Action, BoundKeys, GameplayInputBlocked, InputBlocker},
    interaction::PendingInteraction,
    inventory::{Selection, StorageAccess},
    panels::{Control, Page, PanelNavigation, PanelRoot},
    quests::Tracking,
    session::{GameplayState, Session},
};
use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::Activate, window::PrimaryWindow};

pub(super) const SHORTCUTS: [(Action, Page); 5] = [
    (Action::Career, Page::Paths),
    (Action::Skills, Page::Skills),
    (Action::Journal, Page::Journal),
    (Action::Bag, Page::Bag),
    (Action::Map, Page::Map),
];

pub(super) fn activate(
    event: On<Activate>,
    controls: Query<&Control>,
    (mut panel_navigation, mut state, mut session): (
        ResMut<PanelNavigation>,
        ResMut<GameplayState>,
        ResMut<Session>,
    ),
    (blocked, interaction): (Res<GameplayInputBlocked>, Res<PendingInteraction>),
    (mut tracking, mut bag): (ResMut<Tracking>, ResMut<Selection>),
    (mut browse, mut storage, mut review): (
        ResMut<Browse>,
        ResMut<StorageAccess>,
        ResMut<ReviewState>,
    ),
) {
    let Ok(&control) = controls.get(event.entity) else {
        return;
    };
    if !panel_navigation.open() && (blocked.is_blocked() || interaction.0.is_some()) {
        return;
    }
    if state.pending.is_some() && control != Control::Close {
        return;
    }
    state.error = None;
    match control {
        Control::Shortcut(page) => shortcut(
            &mut panel_navigation,
            &mut state,
            &mut browse,
            &mut bag,
            &mut storage,
            &mut review,
            page,
        ),
        Control::Review(action) => review.open(&panel_navigation, action),
        Control::CancelReview => review.clear(),
        Control::Page(page) => follow(
            &mut panel_navigation,
            &mut state,
            &mut browse,
            &mut storage,
            page,
        ),
        Control::Back => back(
            &mut panel_navigation,
            &mut state,
            &mut browse,
            &mut bag,
            &mut storage,
            &mut review,
        ),
        Control::Submit(action) => {
            review.clear();
            state.submit(&mut session, action);
        }
        Control::Close => {
            if state.career.job.is_some() {
                tracking.clear_waypoint();
            }
            panel_navigation.close();
            review.clear();
            storage.clear();
            browse.close();
        }
    }
}

fn follow(
    panel_navigation: &mut PanelNavigation,
    state: &mut GameplayState,
    browse: &mut Browse,
    storage: &mut StorageAccess,
    page: Page,
) {
    if panel_navigation.follow(page, !storage.is_open()) {
        browse.remember();
    }
    storage.clear();
    state.error = None;
    browse.select_page(page, &state.career);
}

fn shortcut(
    panel_navigation: &mut PanelNavigation,
    state: &mut GameplayState,
    browse: &mut Browse,
    bag: &mut Selection,
    storage: &mut StorageAccess,
    review: &mut ReviewState,
    page: Page,
) {
    match (panel_navigation.page, page) {
        (here, next) if here == next => {
            panel_navigation.close();
            state.error = None;
            browse.close();
            storage.clear();
        }
        (Page::Board, Page::Skills) => {
            follow(panel_navigation, state, browse, storage, Page::Preparation)
        }
        (Page::Preparation, Page::Skills) => {
            back(panel_navigation, state, browse, bag, storage, review)
        }
        _ => {
            panel_navigation.navigate(page);
            browse.clear_history();
            browse.select_page(page, &state.career);
            state.error = None;
            storage.clear();
        }
    }
}

fn back(
    panel_navigation: &mut PanelNavigation,
    state: &mut GameplayState,
    browse: &mut Browse,
    bag: &mut Selection,
    storage: &mut StorageAccess,
    review: &mut ReviewState,
) {
    if review.current(panel_navigation).is_some() {
        review.clear();
        state.error = None;
    } else if panel_navigation.page == Page::Bag && bag.dismiss() {
        state.error = None;
    } else {
        let page = panel_navigation.page;
        state.error = None;
        if panel_navigation.back() {
            browse.restore();
        } else if !panel_navigation.open() {
            browse.close();
        }
        if page != panel_navigation.page {
            storage.clear();
        }
    }
}

pub(super) fn keyboard(
    keys: BoundKeys,
    (mut bag, mut browse, mut storage, mut review): (
        ResMut<Selection>,
        ResMut<Browse>,
        ResMut<StorageAccess>,
        ResMut<ReviewState>,
    ),
    windows: Query<&Window, With<PrimaryWindow>>,
    interaction: Res<PendingInteraction>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut state: ResMut<GameplayState>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    if windows.single().is_ok_and(|w| w.focused)
        && (panel_navigation.open() || (!blocked.is_blocked() && interaction.0.is_none()))
    {
        if panel_navigation.open() && keys.just_pressed(Action::Back) {
            back(
                &mut panel_navigation,
                &mut state,
                &mut browse,
                &mut bag,
                &mut storage,
                &mut review,
            );
        } else if state.pending.is_none()
            && let Some((_, page)) = SHORTCUTS
                .into_iter()
                .find(|(action, _)| keys.just_pressed(*action))
        {
            shortcut(
                &mut panel_navigation,
                &mut state,
                &mut browse,
                &mut bag,
                &mut storage,
                &mut review,
                page,
            );
        }
    }
    if blocked.contains(InputBlocker::Career) != panel_navigation.open() {
        blocked.set(InputBlocker::Career, panel_navigation.open());
    }
}

pub(super) fn cleanup(
    mut commands: Commands,
    roots: Query<Entity, With<PanelRoot>>,
    mut focus: ResMut<InputFocus>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    focus.clear();
    blocked.set(InputBlocker::Career, false);
}
