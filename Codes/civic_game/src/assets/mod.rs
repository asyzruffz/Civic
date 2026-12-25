//! Asset location shared by Bevy's file reader and the scene authoring tools.

mod config;
mod manifest;
mod project;
#[cfg(test)]
mod tests;

pub use manifest::AssetManifest;
#[cfg(test)]
use manifest::Entries;
use std::path::absolute;

use bevy::{
    asset::{AssetPath, AssetPlugin},
    prelude::*,
};
use project::ProjectSource;
use std::path::{Path, PathBuf};

#[derive(Resource, Clone)]
pub struct AssetRoot {
    path: PathBuf,
    project: Option<ProjectSource>,
}

impl AssetRoot {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        Self {
            path: absolute(&path).unwrap_or(path),
            project: None,
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn asset_plugin(&self) -> AssetPlugin {
        AssetPlugin {
            file_path: self.path.to_string_lossy().into_owned(),
            ..default()
        }
    }

    /// Register before AssetPlugin in applications that switch projects in place.
    pub fn register_source(&mut self, app: &mut App) {
        self.project = Some(ProjectSource::register(app, &self.path));
    }

    /// Give the new project a fresh cache identity, even when reopening the same folder.
    pub fn switch_to(&mut self, path: impl Into<PathBuf>) {
        self.path = Self::new(path).path;
        self.project
            .as_mut()
            .expect("register_source before switching asset roots")
            .mount(&self.path);
    }

    pub fn asset_path(&self, relative: impl AsRef<Path>) -> AssetPath<'static> {
        let path = relative.as_ref();
        match &self.project {
            Some(source) => source.asset_path(path),
            None => AssetPath::from_path_buf(path.to_owned()),
        }
    }
}

/// Authored paths use forward slashes and must stay within the configured source.
pub fn valid_asset_path(path: &str) -> bool {
    !path.contains([':', '#', '\\', '\0']) && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
}
