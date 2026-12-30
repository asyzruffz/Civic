//! Read-only data shared by the gameplay panels and the in-world markers.
use super::{Control, PanelNavigation};
use crate::session::GameplayState;
use civic_game::{Career, GameData, Profession};
use civic_ui::{
    GameplayIcon as Icon,
    career::{CareerUi, WindowHeading},
};
use std::ops::Deref;

pub(crate) struct View<'a> {
    pub panel_navigation: &'a PanelNavigation,
    pub career: &'a Career,
    pub state: &'a GameplayState,
    pub data: &'a GameData,
    pub ui: CareerUi<'a>,
    pub compact: bool,
}

impl<'a> Deref for View<'a> {
    type Target = CareerUi<'a>;

    fn deref(&self) -> &Self::Target {
        &self.ui
    }
}

impl View<'_> {
    pub fn icon(&self, role: Profession) -> Icon {
        Icon::Named(role.profile(self.data).icon.clone())
    }

    pub(crate) fn heading_info(&self) -> WindowHeading<'_, Control> {
        WindowHeading {
            back: self
                .panel_navigation
                .back_label()
                .map(|label| (label, Control::Back)),
            error: self.state.error.as_deref(),
        }
    }
}
