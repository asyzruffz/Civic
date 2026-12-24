//! Load an editor project as a single snapshot before replacing the open documents.
use crate::{
    document::{Codec, Library, Result},
    panels::Fonts,
    viewport::View,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use civic_client::VisualCatalog;
use civic_game::{AssetManifest, AssetRoot, PlayerSpawn, SceneSchema, compile_scene_graph};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process,
};

#[derive(Resource)]
pub struct Source(pub PathBuf);

#[derive(SystemParam)]
pub struct Project<'w> {
    pub root: ResMut<'w, AssetRoot>,
    pub visuals: ResMut<'w, VisualCatalog>,
    fonts: ResMut<'w, Fonts>,
}

pub fn load_library(
    mut library: ResMut<Library>,
    root: Res<AssetRoot>,
    visuals: Res<VisualCatalog>,
    schema: Res<SceneSchema>,
    server: Res<AssetServer>,
    source: Res<Source>,
) {
    let result = load_documents(
        &mut library,
        &root,
        &source.0,
        &Codec {
            schema: &schema,
            server: &server,
        },
    )
    .and_then(|()| {
        if let Some(error) = visuals.error() {
            return Err(error.to_string());
        }
        Ok(format!("{} scenes loaded", library.files.len()))
    });
    library.note(result);
}

pub fn load_documents(
    library: &mut Library,
    root: &AssetRoot,
    path: &Path,
    codec: &Codec,
) -> Result<()> {
    let path = path
        .canonicalize()
        .map_err(|e| format!("{}: {e}", path.display()))?;
    library.load(&path, codec)?;
    let Some(manifest) = AssetManifest::discover(root.path())? else {
        return Ok(());
    };
    let scenes = manifest.path("scenes")?;
    if !path.starts_with(scenes.canonicalize().unwrap_or(scenes)) {
        return Ok(());
    }
    library.startup = match fs::read_to_string(manifest.path("startup")?) {
        Ok(key) => key.trim().to_owned(),
        Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
        Err(e) => return Err(format!("Cannot read startup scene: {e}")),
    };
    if path.is_dir() && !library.files.is_empty() {
        let preferred = library
            .files
            .get(&library.startup)
            .filter(|file| file.path.starts_with(&path))
            .or_else(|| {
                library
                    .files
                    .values()
                    .find(|file| file.path.starts_with(&path))
            });
        if let Some(file) = preferred {
            let key = file.doc.info().key.clone();
            library.open(&key)?;
        }
    }
    Ok(())
}

impl Project<'_> {
    pub fn switch(
        &mut self,
        path: &Path,
        library: &mut Library,
        view: &mut View,
        codec: &Codec,
    ) -> Result<String> {
        if library.files.values().any(|file| file.dirty()) {
            return Err("Save your open scenes before changing the asset folder.".into());
        }
        let path = path
            .canonicalize()
            .map_err(|e| format!("Cannot open asset folder: {e}"))?;
        let candidate = AssetRoot::new(&path);
        let mut next = Library::default();
        load_documents(
            &mut next,
            &candidate,
            &candidate.manifest()?.path("scenes")?,
            codec,
        )?;
        let visuals = VisualCatalog::load(&path)?;
        for file in next.files.values() {
            next.check(&file.doc)?;
        }
        if !next.startup.is_empty() && !next.files.contains_key(&next.startup) {
            return Err(format!("Unknown startup scene {}", next.startup));
        }
        next.content_revision = library.content_revision + 1;
        next.revision = library.revision + 1;
        self.root.switch_to(path);
        *self.visuals = visuals;
        *self.fonts = Fonts::load(codec.server, &self.root);
        *view = View::default();
        *library = next;
        Ok(format!(
            "Asset folder loaded · {} scenes",
            library.files.len()
        ))
    }
}

/// Validate the same expanded placements that a gameplay request will instantiate.
pub fn validate_scene(library: &Library, visuals: &VisualCatalog, key: &str) -> Result<usize> {
    inspect_scene(library, visuals, key, key == library.startup)
}

fn inspect_scene(
    library: &Library,
    visuals: &VisualCatalog,
    key: &str,
    require_spawn: bool,
) -> Result<usize> {
    let file = library.files.get(key).ok_or("Open a scene first")?;
    let lookup = |key: &str| library.files.get(key).map(|file| &file.doc);
    let compiled = compile_scene_graph(&file.doc, lookup)?;
    let members = file
        .doc
        .compose_generated(lookup, &compiled.results)
        .map_err(|e| e.to_string())?;
    let mut has_spawn = false;
    for member in &members {
        let Some((source, id)) = &member.source else {
            continue;
        };
        let entity = library.files[source].doc.world.entity(*id);
        has_spawn |= entity.contains::<PlayerSpawn>();
        visuals
            .validate_entity(entity)
            .map_err(|e| format!("{key}/{}: {e}", member.path))?;
    }
    if require_spawn && !has_spawn {
        return Err("Add a player spawn to the scene or one of its links first.".into());
    }
    Ok(members.len())
}

pub fn set_startup(
    library: &mut Library,
    root: &AssetRoot,
    visuals: &VisualCatalog,
) -> Result<String> {
    if library.files.values().any(|file| file.dirty()) {
        return Err("Save all scenes before choosing a startup scene.".into());
    }
    inspect_scene(library, visuals, &library.active, true)?;
    let manifest = root.manifest()?;
    let path = manifest.path("startup")?;
    if !library.active().unwrap().path.starts_with(
        manifest
            .path("scenes")?
            .canonicalize()
            .map_err(|e| e.to_string())?,
    ) {
        return Err("Choose a scene under this project's scene folder.".into());
    }
    let current = fs::read_to_string(&path);
    match current {
        Ok(ref text) if text.trim() == library.startup => {}
        Err(ref e) if e.kind() == ErrorKind::NotFound && library.startup.is_empty() => {}
        _ => return Err("Startup scene changed externally. Reload the asset folder first.".into()),
    }
    let temp = path.with_extension(format!("{}.tmp", process::id()));
    let mut out = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
    use std::io::Write;
    let result = writeln!(out, "{}", library.active).and_then(|_| out.sync_all());
    drop(out);
    if let Err(e) = result.and_then(|_| fs::rename(&temp, &path)) {
        let _ = fs::remove_file(temp);
        return Err(format!("Cannot set startup scene: {e}"));
    }
    library.startup.clone_from(&library.active);
    Ok(format!("Startup scene set to {}", library.active))
}
