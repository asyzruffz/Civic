mod view;

use crate::{flow::Screen, scene::ClientScene};
use bevy::prelude::*;
use view::*;

pub(crate) struct LoadingScreenPlugin;

impl Plugin for LoadingScreenPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ClientScene>()
            .add_systems(OnEnter(Screen::Loading), setup)
            .add_systems(Update, update.run_if(in_state(Screen::Loading)))
            .add_systems(OnExit(Screen::Loading), cleanup);
    }
}
