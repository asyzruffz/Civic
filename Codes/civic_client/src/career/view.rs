//! Read-only data shared by the career pages and the in-world markers.
use super::desk::{Control, Desk};
use crate::{input::GameplayInputBlocked, interaction::PendingInteraction};
use bevy::{ecs::system::SystemParam, prelude::*};
use civic_game::{Career, GameData, Profession};
use civic_ui::{
    GameplayIcon as Icon, UiAssets,
    career::{CareerUi, WindowHeading},
};
use std::ops::Deref;

pub(super) struct View<'a> {
    pub desk: &'a Desk,
    pub career: &'a Career,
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

    pub(super) fn heading_info(&self) -> WindowHeading<'_, Control> {
        WindowHeading {
            back: self.desk.back_label().map(|label| (label, Control::Back)),
            error: self.desk.error.as_deref(),
        }
    }
}

#[derive(SystemParam)]
pub(super) struct CareerPanel<'w> {
    pub desk: Res<'w, Desk>,
    pub data: Res<'w, GameData>,
    pub assets: Res<'w, UiAssets>,
    pub blocked: Res<'w, GameplayInputBlocked>,
    pub interaction: Res<'w, PendingInteraction>,
}
