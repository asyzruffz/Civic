mod locations;
mod requests;

use bevy::prelude::*;
use civic_game::{Career, Character, GameData};
pub(crate) use locations::check_locations;
use requests::expire;
pub(crate) use requests::{execute, interact};

pub(crate) struct CareerPlugin;

impl Plugin for CareerPlugin {
    fn build(&self, app: &mut App) {
        app.register_required_components::<Character, Career>()
            .add_systems(PreUpdate, expire.run_if(resource_exists::<GameData>));
    }
}
