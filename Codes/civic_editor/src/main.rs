mod controls;
mod document;
mod generation;
mod gizmo;
mod inspector;
mod panels;
mod project;
#[cfg(test)]
mod tests;
mod viewport;

use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, theme::UiTheme},
    prelude::*,
    window::{WindowPlugin, WindowResizeConstraints, WindowResolution},
};
use civic_client::VisualCatalog;
use civic_game::{AssetRoot, SceneSchemaPlugin};
use std::path::{Path, PathBuf};

fn validate(root: &AssetRoot, path: &Path) -> Result<(), String> {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, root.asset_plugin(), SceneSchemaPlugin));
    app.finish();
    app.cleanup();
    let mut library = document::Library::default();
    project::load_documents(
        &mut library,
        root,
        path,
        &document::Codec {
            schema: app.world().resource(),
            server: app.world().resource(),
        },
    )?;
    if library.files.is_empty() {
        return Err(format!("No scenes in {}", path.display()));
    }
    let visuals = VisualCatalog::load(root.path())?;
    for key in library.files.keys() {
        let count = project::validate_scene(&library, &visuals, key)?;
        println!("{key} ({count} placements)");
    }
    if !library.startup.is_empty() && !library.files.contains_key(&library.startup) {
        return Err(format!("Unknown startup scene {}", library.startup));
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args = std::env::args_os().skip(1).peekable();
    let check = args.next_if(|arg| arg == "--validate").is_some();
    let mut root = AssetRoot::default();
    let path = match args.next().map(PathBuf::from) {
        None => root.path().join("Scenes"),
        Some(path) if path.is_absolute() || path.exists() => path,
        Some(path) => root.path().join(path),
    };
    if args.next().is_some() {
        return Err("Usage: civic_editor [--validate] [scene file or folder]".into());
    }
    let path = if path.join("Scenes").is_dir() {
        path.join("Scenes")
    } else {
        path
    };
    // Opening a file in another project's Scenes folder selects that project's assets.
    if let Ok(source) = path.canonicalize()
        && let Some(folder) = source.ancestors().find(|p| p.ends_with("Scenes"))
        && let Some(parent) = folder.parent()
    {
        root = AssetRoot::new(parent);
    }
    if check {
        return validate(&root, &path);
    }
    let mut app = App::new();
    root.register_source(&mut app);
    app.insert_resource(project::Source(path))
        .insert_resource(root.clone())
        .add_plugins(DefaultPlugins.set(root.asset_plugin()).set(WindowPlugin {
            primary_window: Some(Window {
                title: "Civic  /  Scene Editor".into(),
                resolution: WindowResolution::new(1440, 900),
                resize_constraints: WindowResizeConstraints {
                    min_width: 1120.,
                    min_height: 680.,
                    ..default()
                },
                ..default()
            }),
            close_when_requested: false,
            ..default()
        }))
        .add_plugins((
            FeathersPlugins,
            SceneSchemaPlugin,
            civic_client::SceneVisualsPlugin,
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .init_resource::<document::Library>()
        .init_resource::<viewport::View>()
        .init_gizmo_group::<gizmo::Handles>()
        .add_message::<controls::Action>()
        .add_plugins(panels::PanelsPlugin)
        .add_systems(
            Startup,
            (project::load_library, viewport::setup, gizmo::setup),
        )
        .add_systems(
            Update,
            (
                (controls::shortcuts, viewport::navigate),
                controls::process,
                viewport::camera,
                viewport::sync,
                viewport::guides,
            )
                .chain(),
        )
        .run();
    Ok(())
}
