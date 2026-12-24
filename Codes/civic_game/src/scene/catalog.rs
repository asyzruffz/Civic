//! Index authored scene keys independently of file and folder names.

use super::{SceneError, SceneInfo, valid_key};
use crate::{AssetRoot, valid_asset_path};
use bevy::{prelude::Resource, reflect::TypePath};
use ron::{from_str as parse_ron, value::RawValue};
use serde::Deserialize;
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

/// Paths are relative to the Bevy asset root. In-memory sources can register paths directly.
#[derive(Resource, Default)]
pub struct SceneCatalog {
    pub(super) paths: HashMap<String, String>,
    pub(super) default_location: String,
}

impl SceneCatalog {
    pub fn load(root: &Path) -> Result<Self, String> {
        let assets = AssetRoot::new(root);
        let root = assets.path();
        let manifest = assets.manifest()?;
        let location = manifest.path("startup")?;
        let key =
            fs::read_to_string(&location).map_err(|e| format!("{}: {e}", location.display()))?;
        let mut catalog = Self::default();
        for file in scene_files(&manifest.path("scenes")?)? {
            let relative = file
                .strip_prefix(root)
                .map_err(|_| format!("Scene outside asset root: {}", file.display()))?
                .to_str()
                .ok_or_else(|| format!("Invalid scene path {}", file.display()))?
                .replace('\\', "/");
            let text = fs::read_to_string(&file).map_err(|e| format!("{relative}: {e}"))?;
            let key = scene_key(&text).map_err(|e| format!("{relative}: {e}"))?;
            catalog
                .register(&key, &relative)
                .map_err(|e| format!("{relative}: {e}"))?;
        }
        catalog
            .set_default_location(key.trim())
            .map_err(|e| format!("{}: {e}", location.display()))?;
        Ok(catalog)
    }

    pub fn register(&mut self, key: &str, path: &str) -> Result<(), SceneError> {
        if !valid_key(key) || !path.ends_with(".scn.ron") || !valid_asset_path(path) {
            return Err(SceneError::new(
                key,
                format!("invalid scene key or path {path}"),
            ));
        }
        if let Some(original) = self.paths.get(key) {
            return Err(SceneError::new(
                key,
                format!("duplicate catalog key already in {original}"),
            ));
        }
        self.paths.insert(key.to_owned(), path.to_owned());
        Ok(())
    }

    pub fn default_location(&self) -> &str {
        &self.default_location
    }

    pub fn set_default_location(&mut self, key: &str) -> Result<(), SceneError> {
        if !self.paths.contains_key(key) {
            return Err(SceneError::new(key, "unknown default location"));
        }
        self.default_location = key.to_owned();
        Ok(())
    }
}

/// Discover regular scene files in deterministic order without following directory links.
pub fn scene_files(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    collect(directory, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect(directory: &Path, files: &mut Vec<PathBuf>) -> Result<(), String> {
    let context = |error| format!("{}: {error}", directory.display());
    for entry in fs::read_dir(directory).map_err(context)? {
        let entry = entry.map_err(context)?;
        let kind = entry.file_type().map_err(context)?;
        if kind.is_dir() {
            collect(&entry.path(), files)?;
        } else if kind.is_file() && entry.file_name().to_string_lossy().ends_with(".scn.ron") {
            files.push(entry.path());
        }
    }
    Ok(())
}

// Read only the identity field. Bevy loads and validates all components through SceneSchema.
fn scene_key(text: &str) -> Result<String, String> {
    #[derive(Deserialize)]
    struct Document {
        entities: HashMap<u64, Entity>,
    }

    #[derive(Deserialize)]
    struct Entity {
        components: HashMap<String, Box<RawValue>>,
    }

    #[derive(Deserialize)]
    struct Identity {
        key: String,
    }

    let doc = parse_ron::<Document>(text).map_err(|e| e.to_string())?;
    let mut metadata = doc
        .entities
        .values()
        .filter_map(|entity| entity.components.get(SceneInfo::type_path()));
    let info = metadata.next().ok_or("missing SceneInfo")?;
    if metadata.next().is_some() {
        return Err("multiple SceneInfo entries".into());
    }
    info.into_rust::<Identity>()
        .map(|info| info.key)
        .map_err(|e| e.to_string())
}
