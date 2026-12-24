//! Client presentation and application screens.

pub mod animation;
mod app_info;
pub mod assets;
pub mod camera;
mod career;
pub mod character;
mod console;
mod flow;
pub mod input;
mod interaction;
mod loading_screen;
mod pause_menu;
mod scene;
mod session;
mod settings;
mod title_screen;

pub use app_info::NAME;
use bevy::prelude::*;
use civic_game::{CivicScenePlugin, GameDataPlugin, SimulationPlugin};
pub use scene::{SceneVisualsPlugin, VisualCatalog};

/// Client feature composition; the executable supplies engine and presentation resources.
pub struct CivicClientPlugin {
    pub version: &'static str,
}

impl Plugin for CivicClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<flow::Screen>().add_plugins((
            assets::ClientAssetsPlugin,
            CivicScenePlugin,
            scene::SceneVisualsPlugin,
            input::PlayerInputPlugin,
            SimulationPlugin,
            interaction::InteractionPlugin,
            console::ConsolePlugin,
            camera::OrbitCameraPlugin,
            character::CharacterPresentationPlugin,
            animation::AnimationPlaybackPlugin,
        ));
        app.add_plugins((
            GameDataPlugin,
            career::CareerPlugin,
            loading_screen::LoadingScreenPlugin,
            pause_menu::PauseMenuPlugin,
            settings::SettingsPlugin,
            title_screen::TitleScreenPlugin {
                version: self.version,
            },
            scene::SandboxPlugin,
            session::SessionPlugin,
        ));
    }
}
