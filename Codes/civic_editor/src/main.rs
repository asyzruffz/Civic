use bevy::{
    asset::AssetPlugin,
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
    window::{WindowPlugin, WindowResizeConstraints, WindowResolution},
};
use civic_game::CivicScenePlugin;

mod controls;
mod document;
mod generation;
mod gizmo;
mod inspector;
mod panels;
#[cfg(test)]
mod tests;
mod viewport;

#[derive(Resource)]
struct Source(std::path::PathBuf);

fn load_library(
    mut lib: ResMut<document::Library>,
    schema: Res<civic_game::SceneSchema>,
    server: Res<AssetServer>,
    source: Res<Source>,
) {
    let result = lib
        .load(
            &source.0,
            &document::Codec {
                schema: &schema,
                server: &server,
            },
        )
        .map(|()| format!("{}   /   {}", lib.active, lib.selected));
    lib.note(result);
}

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets");

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let validate = args.next_if(|arg| arg == "--validate").is_some();
    let path = args
        .next()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::Path::new(ASSETS).join("Scenes"));
    if args.next().is_some() {
        return Err("Usage: civic_editor [--validate] [scene file or folder]".into());
    }
    let path = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if validate {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin));
        app.finish();
        app.cleanup();
        let mut library = document::Library::default();
        library.load(
            &path,
            &document::Codec {
                schema: app.world().resource(),
                server: app.world().resource(),
            },
        )?;
        for (key, file) in &library.files {
            let members = library.check(&file.doc)?;
            println!("{key} ({} placements)", members.len());
        }
        return Ok(());
    }
    App::new()
        .insert_resource(Source(path))
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: ASSETS.into(),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Civic  /  Scene Editor".into(),
                        resolution: WindowResolution::new(1360, 840),
                        resize_constraints: WindowResizeConstraints {
                            min_width: 1040.,
                            min_height: 680.,
                            ..default()
                        },
                        ..default()
                    }),
                    close_when_requested: false,
                    ..default()
                }),
        )
        .add_plugins((
            FeathersPlugins,
            CivicScenePlugin,
            civic_client::SceneVisualsPlugin,
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .init_resource::<document::Library>()
        .init_resource::<panels::Fonts>()
        .init_resource::<viewport::View>()
        .init_gizmo_group::<gizmo::Handles>()
        .add_message::<controls::Action>()
        .add_observer(panels::activate)
        .add_systems(Startup, (load_library, viewport::setup, gizmo::setup))
        .add_systems(
            Update,
            (
                (controls::shortcuts, panels::interact, viewport::navigate),
                controls::process,
                viewport::camera,
                viewport::sync,
                viewport::guides,
                panels::build,
                panels::toolbar,
            )
                .chain(),
        )
        .run();
    Ok(())
}
