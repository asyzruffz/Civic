use super::Browse;
use crate::{
    input::GameplayInputBlocked,
    panels::{Page, PanelNavigation},
    quests::Tracking,
    session::GameplayState,
};
use bevy::prelude::*;
use civic_game::{Career, GameData, Kit, Profession};

#[derive(Event)]
pub(crate) struct OpenBoard;

#[derive(Event, Component, Clone)]
pub(crate) struct OpenVisit {
    pub key: String,
    pub offers: Vec<Profession>,
    pub career: Box<Career>,
}

pub(crate) fn open_board(
    _: On<OpenBoard>,
    data: Res<GameData>,
    tracking: Option<Res<Tracking>>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut state: ResMut<GameplayState>,
    mut browse: ResMut<Browse>,
    blocked: Option<Res<GameplayInputBlocked>>,
) {
    if blocked.is_none_or(|b| !b.is_blocked()) && !panel_navigation.open() {
        browse.location = None;
        state.error = None;
        if state.career.job.is_some() {
            panel_navigation.navigate(Page::Journal);
        } else {
            let choices = state.career.offers(&data).collect();
            show_offers(
                &mut panel_navigation,
                &state,
                &mut browse,
                &data,
                tracking.as_deref(),
                choices,
            );
        }
    }
}

pub(crate) fn open_visit(
    visit: On<OpenVisit>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut state: ResMut<GameplayState>,
    mut browse: ResMut<Browse>,
    data: Res<GameData>,
    tracking: Option<Res<Tracking>>,
) {
    state.career = *visit.career.clone();
    state.error = None;
    browse.location = Some(visit.key.clone());
    browse.clear_history();
    if state.career.job.is_some() {
        panel_navigation.navigate(Page::Field);
    } else if !visit.offers.is_empty() {
        show_offers(
            &mut panel_navigation,
            &state,
            &mut browse,
            &data,
            tracking.as_deref(),
            visit.offers.clone(),
        );
    }
}

pub(super) fn show_offers(
    panel_navigation: &mut PanelNavigation,
    state: &GameplayState,
    browse: &mut Browse,
    data: &GameData,
    tracking: Option<&Tracking>,
    offers: Vec<Profession>,
) {
    let Some(&first) = offers.first() else { return };
    browse.selected = tracking
        .and_then(|tracking| tracking.suggested(&state.career, data))
        .filter(|r| offers.contains(r))
        .unwrap_or(first);
    browse.offers = offers;
    browse.kit = Kit::Loan;
    browse.clear_history();
    panel_navigation.navigate(Page::Board);
}

pub(super) fn tier_roles(data: &GameData, tier: u8) -> impl Iterator<Item = Profession> + '_ {
    data.professions()
        .filter(move |role| role.profile(data).stage == tier)
}

pub(super) fn select_tier(state: &GameplayState, browse: &mut Browse, data: &GameData, tier: u8) {
    let active = state.career.active;
    if let Some(role) =
        tier_roles(data, tier).min_by_key(|&r| (r != active, !state.career.unlocked(r)))
    {
        browse.selected = role;
    }
}
