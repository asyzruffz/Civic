//! Validated, immutable gameplay definitions shared by both endpoints.
mod anchors;
mod catalog;
mod loading;
#[cfg(test)]
mod tests;
mod validation;

pub use anchors::QuestAnchor;
pub use catalog::{CareerBalance, CareerRules, Contact, GameData, QualityBonus, Site};

use crate::{AssetRoot, SceneLoadingSet};
use bevy::prelude::*;

pub(crate) use loading::DataError;

pub struct GameDataPlugin;

impl Plugin for GameDataPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AssetRoot>().add_systems(
            PreUpdate,
            anchors::bind
                .after(SceneLoadingSet)
                .run_if(resource_exists::<GameData>),
        );
        loading::install(app);
    }
}
