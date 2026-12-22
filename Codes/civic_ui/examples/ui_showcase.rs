//! Component catalog, kept as a developer example.
#[path = "showcase/mod.rs"]
mod showcase;

use bevy::{
    input_focus::tab_navigation::TabNavigationPlugin,
    prelude::*,
    window::{Window, WindowPlugin, WindowResolution},
};
use civic_game::AssetRoot;
use civic_ui::CivicUiPlugin;

fn main() {
    let root = AssetRoot::default();
    App::new()
        .insert_resource(root.clone())
        .add_plugins(DefaultPlugins.set(root.asset_plugin()).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Civic UI — Component Showcase".into(),
                resolution: WindowResolution::new(1440, 900),
                ..default()
            }),
            ..default()
        }))
        .add_plugins((TabNavigationPlugin, CivicUiPlugin))
        .add_systems(Startup, showcase::setup)
        .add_systems(
            Update,
            (
                showcase::sync_showcase,
                showcase::sync_showcase_page,
                showcase::sync_gallery,
            ),
        )
        .run();
}
