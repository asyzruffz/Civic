use super::GameData;
use crate::AssetRoot;
use bevy::prelude::*;

#[derive(Resource)]
pub(crate) struct DataError(pub String);

pub(super) fn install(app: &mut App) {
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
