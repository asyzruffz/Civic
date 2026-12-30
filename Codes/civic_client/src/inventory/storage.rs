//! Access to the locker or workstation currently opened in the world.
use crate::{
    panels::{Page, PanelNavigation},
    session::{GameplayState, Session, StorageGranted, StorageRequested},
};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct StorageAccess {
    key: Option<String>,
    position: Option<Vec3>,
    pending: Option<(u64, String, Vec3)>,
}

impl StorageAccess {
    pub(crate) fn open(&mut self, key: String, position: Option<Vec3>) {
        self.key = Some(key);
        self.position = position;
    }

    pub(crate) fn clear(&mut self) {
        self.key = None;
        self.position = None;
        self.pending = None;
    }

    pub(crate) fn key(&self) -> Option<&str> {
        self.key.as_deref()
    }

    pub(crate) fn is_open(&self) -> bool {
        self.key.is_some()
    }
}

pub(super) fn sync(
    mut panel_navigation: ResMut<PanelNavigation>,
    mut access: ResMut<StorageAccess>,
    mut state: ResMut<GameplayState>,
    session: Option<Res<Session>>,
) {
    if access
        .pending
        .as_ref()
        .is_some_and(|(id, _, _)| state.pending != Some(*id))
    {
        access.pending = None;
    }
    if !access.is_open() {
        return;
    }
    if panel_navigation.page != Page::Bag {
        access.clear();
    } else if session.is_some_and(|s| s.position() != access.position) {
        access.clear();
        panel_navigation.close();
        state.error = None;
    }
}

pub(super) fn requested(event: On<StorageRequested>, mut access: ResMut<StorageAccess>) {
    access.pending = Some((event.id, event.key.clone(), event.position));
}

pub(super) fn granted(
    event: On<StorageGranted>,
    mut panel_navigation: ResMut<PanelNavigation>,
    mut access: ResMut<StorageAccess>,
    mut state: ResMut<GameplayState>,
) {
    let requested = access.pending.take();
    if !panel_navigation.open()
        && requested.as_ref().is_some_and(|(id, key, position)| {
            *id == event.id && *key == event.key && Some(*position) == event.position
        })
    {
        state.career = *event.career.clone();
        state.error = None;
        panel_navigation.navigate(Page::Bag);
        access.open(event.key.clone(), event.position);
    }
}
