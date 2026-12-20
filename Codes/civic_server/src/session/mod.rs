mod requests;

use bevy::prelude::*;
use requests::*;

pub(crate) struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RequestHistory>()
            .add_systems(Update, handle_requests);
    }
}
