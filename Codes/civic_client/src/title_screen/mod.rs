mod about;
mod main_menu;
mod menu_state;
mod navigation;
mod scene;

use about::*;
use bevy::prelude::*;
use main_menu::*;
use menu_state::*;
use navigation::*;
use scene::*;

use crate::flow::Screen;

pub struct TitleScreenPlugin {
    pub version: &'static str,
}

impl Plugin for TitleScreenPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AppVersion(self.version))
            .init_resource::<MenuView>()
            .add_systems(OnEnter(Screen::Title), setup)
            .add_systems(OnExit(Screen::Title), cleanup)
            .add_systems(Update, sync_menu_view.run_if(in_state(Screen::Title)));
    }
}
