//! Profession choices made while browsing offers and progression.
use crate::{
    input::GameplayInputBlocked,
    interaction::PendingInteraction,
    panels::{Page, PanelNavigation},
    session::GameplayState,
};
use bevy::{prelude::*, ui_widgets::Activate};
use civic_game::{GameData, Kit, Profession};

/// Local choices made while browsing a career and visiting a requester.
#[derive(Resource)]
pub(crate) struct Browse {
    pub selected: Profession,
    pub kit: Kit,
    pub location: Option<String>,
    pub offers: Vec<Profession>,
    history: Vec<Profession>,
}

impl Browse {
    pub(crate) fn new(data: &GameData) -> Self {
        Self {
            selected: data.rules.starter,
            kit: Kit::default(),
            location: None,
            offers: Vec::new(),
            history: Vec::new(),
        }
    }

    pub(crate) fn remember(&mut self) {
        self.history.push(self.selected);
    }

    pub(crate) fn restore(&mut self) {
        if let Some(role) = self.history.pop() {
            self.selected = role;
        }
    }

    pub(crate) fn clear_history(&mut self) {
        self.history.clear();
    }

    pub(crate) fn select_page(&mut self, page: Page, career: &civic_game::Career) {
        match page {
            Page::Paths => self.selected = career.active,
            Page::Skills => {
                self.selected = career.job.as_ref().map_or(career.active, |job| job.role)
            }
            _ => {}
        }
    }

    pub(crate) fn close(&mut self) {
        self.location = None;
        self.offers.clear();
        self.clear_history();
    }
}

pub(super) fn clear_closed(panel_navigation: Res<PanelNavigation>, mut browse: ResMut<Browse>) {
    if panel_navigation.is_changed()
        && !panel_navigation.open()
        && (browse.location.is_some() || !browse.offers.is_empty() || !browse.history.is_empty())
    {
        browse.close();
    }
}

pub(super) fn assignment_changed(
    event: On<crate::session::AssignmentChanged>,
    panel_navigation: Res<PanelNavigation>,
    state: Res<GameplayState>,
    mut browse: ResMut<Browse>,
) {
    if event.ended && panel_navigation.page == Page::Skills {
        browse.clear_history();
        browse.select_page(Page::Skills, &state.career);
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Tier(u8),
    Select(Profession),
    Kit(Kit),
}

pub(crate) fn activate(
    event: On<Activate>,
    choices: Query<&Choice>,
    data: Res<GameData>,
    (panel_navigation, mut state): (Res<PanelNavigation>, ResMut<GameplayState>),
    mut browse: ResMut<Browse>,
    blocked: Option<Res<GameplayInputBlocked>>,
    interaction: Option<Res<PendingInteraction>>,
) {
    let Ok(&choice) = choices.get(event.entity) else {
        return;
    };
    if (!panel_navigation.open()
        && (blocked.is_some_and(|b| b.is_blocked()) || interaction.is_some_and(|i| i.0.is_some())))
        || state.pending.is_some()
    {
        return;
    }
    state.error = None;
    match choice {
        Choice::Tier(tier) => super::visits::select_tier(&state, &mut browse, &data, tier),
        Choice::Select(role) => {
            browse.selected = role;
            browse.kit = Kit::Loan;
        }
        Choice::Kit(kit) => browse.kit = kit,
    }
}
