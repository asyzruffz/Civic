mod locations;
mod requests;
mod storage;

use bevy::prelude::*;
use civic_game::{Career, Character, GameData};
pub(crate) use locations::check_locations;
use requests::expire;
pub(crate) use requests::{execute, interact};
pub(crate) use storage::open_storage;

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        let Some(data) = app.world().get_resource::<GameData>() else {
            return;
        };
        let starter = data.rules.starter;
        app.register_required_components_with::<Character, Career>(move || Career::new(starter))
            .add_systems(PreUpdate, expire.run_if(resource_exists::<GameData>));
    }
}
