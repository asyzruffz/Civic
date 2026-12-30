mod bag;
mod drag;
mod placement;
mod selection;
mod slots;
mod station;
mod storage;
#[cfg(test)]
mod tests;
mod view;

pub(crate) use bag::{dialog, load, locker, show};
pub(crate) use selection::{Choice, Selection};
pub(crate) use slots::icon;
pub(crate) use storage::StorageAccess;
pub(crate) use view::BagView;

use crate::{
    flow::Screen,
    panels::{self, PanelSystems},
};
use bevy::prelude::*;

pub(crate) struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        panels::install(app);
        app.init_resource::<Selection>()
            .init_resource::<StorageAccess>()
            .add_observer(storage::requested)
            .add_observer(storage::granted)
            .add_observer(selection::activate)
            .add_observer(drag::begin)
            .add_observer(drag::follow)
            .add_observer(drag::enter)
            .add_observer(drag::leave)
            .add_observer(drag::drop_item)
            .add_observer(drag::finish)
            .add_observer(drag::cancel)
            .add_systems(
                Update,
                (storage::sync, selection::sync)
                    .chain()
                    .in_set(PanelSystems::Selection),
            )
            .add_systems(Update, drag::hover_counts.in_set(PanelSystems::Hover))
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut selection: ResMut<Selection>| *selection = Selection::default(),
            )
            .add_systems(
                OnExit(Screen::Gameplay),
                |mut access: ResMut<StorageAccess>| access.clear(),
            );
    }
}
