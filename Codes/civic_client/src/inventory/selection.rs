//! Slot selection and previews stay local until an action is submitted.
use super::{StorageAccess, bag::locker, drag, placement::Moving, slots};
use crate::{
    panels::{Page, PanelNavigation},
    session::{GameplayState, Session},
};
use bevy::{prelude::*, ui_widgets::Activate};
use civic_game::{BagAction as Action, CareerAction, GameData, ItemId, Location};

#[derive(Resource, Default)]
pub(crate) struct Selection {
    pub(super) inspect: bool,
    pub(super) moving: Option<Moving>,
    pub(super) shelf: usize,
    pub(super) item: Option<ItemId>,
    pub(super) amount: u8,
    pub(super) preview: Option<(Action, u64)>,
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Choice {
    Done,
    Shelf(usize),
    Item(ItemId),
    Move(ItemId),
    Split(ItemId, u8),
    Portion(u8),
    StopMoving,
    Amount(u8),
    Preview(Action),
    Cancel,
    Confirm,
}

impl Selection {
    fn stale(&self, revision: u64) -> bool {
        self.moving
            .is_some_and(|moving| moving.revision != revision)
            || self
                .preview
                .is_some_and(|(_, expected)| expected != revision)
    }

    pub fn dismiss(&mut self) -> bool {
        self.preview.take().is_some()
            || self.moving.take().is_some()
            || std::mem::take(&mut self.inspect)
    }
}

pub(super) fn available(
    state: &GameplayState,
    storage: &StorageAccess,
    data: &civic_game::GameData,
    action: Action,
) -> bool {
    action
        .access(&state.career, data)
        .is_ok_and(|access| access.allows(data, storage.key()))
}

pub(super) fn select(
    menu: &mut Selection,
    state: &mut GameplayState,
    storage: &StorageAccess,
    session: &mut Session,
    data: &civic_game::GameData,
    choice: Choice,
) {
    match choice {
        Choice::Item(id) | Choice::Move(id) | Choice::Split(id, _)
            if state
                .career
                .inventory
                .get(id)
                .is_none_or(|i| match i.location {
                    Location::Bag | Location::Primary | Location::Utility => false,
                    Location::Locker => !locker(storage, data),
                    Location::Tray => !available(state, storage, data, Action::CollectTray),
                    _ => true,
                }) =>
        {
            return;
        }
        Choice::Shelf(index) if !locker(storage, data) || index >= slots::SHELVES => return,
        Choice::Preview(action) if !available(state, storage, data, action) => return,
        _ => {}
    }

    let pending = menu.preview.take();
    match choice {
        Choice::Done => menu.inspect = false,
        Choice::Shelf(shelf) if menu.moving.is_some() => menu.shelf = shelf,
        Choice::Shelf(shelf) => *menu = Selection { shelf, ..default() },
        Choice::Move(id) | Choice::Split(id, _) => {
            menu.inspect = false;
            menu.item = Some(id);
            menu.moving = Some(Moving {
                id,
                revision: state.career.inventory.revision(),
                quantity: if let Choice::Split(_, n) = choice {
                    Some(n)
                } else {
                    None
                },
            });
        }
        Choice::Portion(n) => {
            menu.preview = pending;
            if let Some((Action::Place { quantity, .. }, _)) = &mut menu.preview {
                *quantity = Some(n);
            }
        }
        Choice::StopMoving => menu.moving = None,
        Choice::Preview(
            action @ Action::Place {
                id,
                location,
                index,
                quantity,
            },
        ) => {
            let stock = &state.career.inventory;
            let revision = stock.revision();
            if menu
                .moving
                .take()
                .is_some_and(|expected| (expected.id, expected.revision) != (id, revision))
            {
                state.error = Some(civic_game::BagError::Stale.message());
                return;
            }
            if quantity.is_none() && stock.get(id).is_some_and(|i| i.location == location) {
                match state.career.preview_bag(data, action) {
                    Ok((after, _)) => {
                        menu.item = after.at(location, index).map(|i| i.id);
                        menu.amount = 1;
                        state.submit(session, CareerAction::Bag { revision, action });
                    }
                    Err(reason) => state.error = Some(reason.message()),
                }
            } else {
                menu.preview = Some((action, revision));
            }
        }
        Choice::Item(id) => {
            menu.moving = None;
            menu.item = Some(id);
            menu.inspect = storage.is_open();
            menu.amount = 1;
        }
        Choice::Amount(n) => menu.amount = n,
        Choice::Preview(action) => menu.preview = Some((action, state.career.inventory.revision())),
        Choice::Cancel => {}
        Choice::Confirm => {
            if let Some((action, revision)) = pending {
                menu.amount = 1;
                menu.inspect = false;
                if available(state, storage, data, action)
                    && revision == state.career.inventory.revision()
                    && state.career.preview_bag(data, action).is_ok()
                {
                    state.submit(session, CareerAction::Bag { revision, action });
                } else {
                    state.error = Some(civic_game::BagError::Stale.message());
                }
            }
        }
    }
}

pub(super) fn activate(
    event: On<Activate>,
    choices: Query<&Choice>,
    mut state: ResMut<GameplayState>,
    storage: Res<StorageAccess>,
    panel_navigation: Res<PanelNavigation>,
    mut menu: ResMut<Selection>,
    mut session: ResMut<Session>,
    data: Res<GameData>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    let Ok(&choice) = choices.get(event.entity) else {
        return;
    };
    if panel_navigation.page != Page::Bag || state.pending.is_some() {
        return;
    }
    let choice = if let Choice::Item(id) = choice
        && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
    {
        drag::quick(&state, &storage, &data, id).unwrap_or(choice)
    } else {
        choice
    };
    state.error = None;
    select(&mut menu, &mut state, &storage, &mut session, &data, choice);
}

pub(super) fn sync(
    panel_navigation: Res<PanelNavigation>,
    mut state: ResMut<GameplayState>,
    mut selection: ResMut<Selection>,
) {
    if !panel_navigation.is_changed() && !state.is_changed() {
        return;
    }
    if panel_navigation.page != Page::Bag {
        *selection = Selection::default();
    } else if selection.stale(state.career.inventory.revision()) {
        selection.moving = None;
        selection.preview = None;
        state.error = Some(civic_game::BagError::Stale.message());
    }
}
