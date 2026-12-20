mod catalog;
mod loading;
mod status;

pub use catalog::{CharacterAssets, ClientAssets, MarketAssets};
pub use loading::retry_loading;
pub use status::AssetStatus;

use bevy::prelude::*;
use loading::*;

pub struct ClientAssetsPlugin;

impl Plugin for ClientAssetsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientAssets>()
            .init_resource::<AssetStatus>()
            .add_systems(Update, check_loading);
    }
}
