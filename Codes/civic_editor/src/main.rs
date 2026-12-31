mod agent;
mod cli;
mod controls;
mod document;
mod generation;
mod gizmo;
mod inspector;
mod layout;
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
use civic_client::{SceneVisualsPlugin, VisualCatalog};
use civic_game::{AssetManifest, AssetRoot, SceneSchemaPlugin};
use clap::Parser;
use std::path::Path;

fn validate(root: &AssetRoot, path: &Path, check_layout: bool) -> Result<(), String> {
    let mut app = App::new();
    app.insert_resource(root.clone()).add_plugins((
        MinimalPlugins,
        root.asset_plugin(),
        SceneSchemaPlugin,
    ));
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
    if check_layout {
        project::validate_scene(&library, &visuals, &library.active)?;
        let report = layout::Report::inspect(&library, None)?;
        println!("{}", report.summary(None));
        return report.require_clear();
    }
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
    let args = cli::Args::parse();
    if let Some(cli::Command::Send { dir, command }) = args.command {
        return agent::send(&dir, command);
    }
    let mut root = AssetRoot::configured()?;
    let path = match args.scene {
        None => root.manifest()?.path("scenes")?,
        Some(path) if path.is_absolute() || path.exists() => path,
        Some(path) => root.path().join(path),
    };
    let mut path = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    if let Some(manifest) = AssetManifest::containing(&path)? {
        root = AssetRoot::new(manifest.root());
        if path == manifest.root() {
            path = manifest.path("scenes")?;
        }
    }
    if args.validate || args.check_layout {
        return validate(&root, &path, args.check_layout);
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
        .add_plugins((FeathersPlugins, SceneSchemaPlugin, SceneVisualsPlugin))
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
        );
    if let Some(folder) = args.agent {
        app.add_plugins(agent::AgentPlugin::new(folder)?);
    }
    app.run();
    Ok(())
}
