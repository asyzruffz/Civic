use bevy::{
    input_focus::tab_navigation::TabNavigationPlugin,
    prelude::*,
    window::{Window, WindowPlugin, WindowResizeConstraints, WindowResolution},
};
use civic_client::{CivicClientPlugin, NAME, assets::ClientAssets};
use civic_game::AssetRoot;
use civic_ui::CivicUiPlugin;

fn main() -> Result<(), String> {
    let root = AssetRoot::configured()?;
    let mut app = App::new();
    app.insert_resource(root.clone())
        .add_plugins(DefaultPlugins.set(root.asset_plugin()).set(WindowPlugin {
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
        }));
    ClientAssets::install(&mut app)?;
    app.add_plugins((
        TabNavigationPlugin,
        CivicUiPlugin,
        CivicClientPlugin {
            version: env!("CARGO_PKG_VERSION"),
        },
    ))
    .run();
    Ok(())
}
