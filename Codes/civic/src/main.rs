use bevy::{
    asset::AssetPlugin,
    input_focus::tab_navigation::TabNavigationPlugin,
    prelude::*,
    window::{Window, WindowPlugin, WindowResizeConstraints, WindowResolution},
};
use civic_ui::CivicUiPlugin;

mod app_info;
mod title_screen;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets").into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: app_info::NAME.into(),
                        resolution: WindowResolution::new(1440, 900),
                        resize_constraints: WindowResizeConstraints {
                            min_width: 960.0,
                            min_height: 640.0,
                            ..default()
                        },
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            TabNavigationPlugin,
            CivicUiPlugin,
            title_screen::TitleScreenPlugin,
        ))
        .run();
}
