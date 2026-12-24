mod catalog;
mod character;
mod loading;
mod status;

pub use catalog::{CharacterAssets, ClientAssets};
pub use loading::retry_loading;
pub use status::AssetStatus;

use bevy::prelude::*;
use civic_game::AssetRoot;
use loading::*;

pub struct ClientAssetsPlugin;

impl Plugin for ClientAssetsPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<ClientAssets>() {
            app.init_resource::<AssetRoot>();
            ClientAssets::install(app).expect("Invalid client asset configuration");
        }
        app.init_resource::<AssetStatus>()
            .add_systems(Update, check_loading);
    }
}
