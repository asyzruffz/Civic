//! Validated, immutable gameplay definitions shared by both endpoints.
mod anchors;
mod catalog;
mod validation;

pub use anchors::QuestAnchor;
pub use catalog::{Contact, GameData, Market, Site};

use crate::{AssetRoot, SceneLoadingSet};
use bevy::prelude::*;

#[derive(Resource)]
pub(crate) struct DataError(pub String);

pub struct GameDataPlugin;

impl Plugin for GameDataPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AssetRoot>().add_systems(
            PreUpdate,
            anchors::bind
                .after(SceneLoadingSet)
                .run_if(resource_exists::<GameData>),
        );
        match GameData::load(app.world().resource::<AssetRoot>()) {
            Ok(data) => {
                app.insert_resource(data);
            }
            Err(error) => {
                eprintln!("Invalid gameplay data: {error}");
                app.insert_resource(DataError(error));
            }
        }
    }
}
