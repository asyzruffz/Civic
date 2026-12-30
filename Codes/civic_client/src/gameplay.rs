//! Compose the client features that present and interact with a gameplay session.
use crate::{
    atlas::AtlasPlugin, career::CareerPlugin, interface::InterfacePlugin,
    inventory::InventoryPlugin, quests::QuestsPlugin, work::WorkPlugin,
};
use bevy::prelude::*;
use civic_game::GameData;

pub(crate) struct GameplayPlugin;

impl Plugin for GameplayPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<GameData>() {
            return;
        }
        app.add_plugins((
            InterfacePlugin,
            QuestsPlugin,
            WorkPlugin,
            CareerPlugin,
            InventoryPlugin,
            AtlasPlugin,
        ));
    }
}
