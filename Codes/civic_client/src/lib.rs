//! Client presentation and application screens.

mod app_info;
mod flow;
mod sandbox;
mod title_screen;

pub use app_info::NAME;
use bevy::prelude::*;

/// Client feature composition; the executable supplies engine and simulation plugins.
pub struct CivicClientPlugin {
    pub version: &'static str,
}

impl Plugin for CivicClientPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<flow::Screen>().add_plugins((
            title_screen::TitleScreenPlugin {
                version: self.version,
            },
            sandbox::SandboxPlugin,
        ));
    }
}
