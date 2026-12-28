//! Read-only data shared by the career pages and the in-world markers.
use super::desk::{Control, Desk, Page};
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
        let c = self.career;
        let page = self.desk.page;
        let title = match page {
            Page::Paths => "Career",
            Page::Skills => "Skills",
            Page::Preparation => "Prepare for work",
            Page::Board | Page::Field => self
                .desk
                .location
                .as_deref()
                .and_then(|key| self.data.name(key))
                .unwrap_or("Job directory"),
            Page::Journal => "Quest journal",
            Page::Bag => "Inventory",
            Page::World => unreachable!(),
        };
        WindowHeading {
            title,
            subtitle: match page {
                Page::Paths => Some(format!("{} career XP", c.xp)),
                Page::Journal | Page::Field => None,
                _ => Some(format!(
                    "{}   /   {} XP",
                    c.active.profile(self.data).name,
                    c.xp
                )),
            },
            balance: (!matches!(page, Page::Paths | Page::Field))
                .then(|| format!("{} credits    •    {} reputation", c.credits, c.reputation)),
            deadline: c.job.as_ref().map(|j| j.deadline),
            back: (page == Page::Preparation).then_some(Control::Page(Page::Board)),
            close: Control::Close,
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
