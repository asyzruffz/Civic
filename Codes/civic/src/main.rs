use bevy::{
    asset::AssetPlugin,
    input_focus::tab_navigation::TabNavigationPlugin,
    prelude::*,
    window::{Window, WindowPlugin, WindowResizeConstraints, WindowResolution},
};
use civic_client::{CivicClientPlugin, NAME};
use civic_ui::CivicUiPlugin;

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
                        title: NAME.into(),
                        resolution: WindowResolution::new(1440, 900),
                        position: WindowPosition::Centered(MonitorSelection::Primary),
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
            CivicClientPlugin {
                version: env!("CARGO_PKG_VERSION"),
            },
        ))
        .run();
}
