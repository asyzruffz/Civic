//! A versioned Bevy source for tools which can open another asset root at runtime.
//! The prefix is a directory, so relative glTF textures keep the same project identity.

use bevy::{
    asset::{
        AssetPath,
        io::{
            AssetReader, AssetReaderError, AssetSourceBuilder, PathStream, Reader, VecReader,
            file::FileAssetReader,
        },
    },
    prelude::*,
    tasks::futures_lite::StreamExt,
};
use std::{
    path::{Component, Path, PathBuf},
    sync::{Arc, RwLock},
};

const SOURCE: &str = "project";

#[derive(Clone)]
pub(super) struct ProjectSource {
    generation: usize,
    reader: ProjectReader,
}

impl ProjectSource {
    pub(super) fn register(app: &mut App, path: &Path) -> Self {
        let reader = ProjectReader::default();
        let source = reader.clone();
        app.register_asset_source(
            SOURCE,
            AssetSourceBuilder::new(move || Box::new(source.clone())),
        );
        let mut project = Self {
            generation: 0,
            reader,
        };
        project.mount(path);
        project
    }

    pub(super) fn mount(&mut self, root: &Path) {
        let mut roots = self.reader.0.write().unwrap();
        self.generation = roots.len();
        roots.push(Arc::new(FileAssetReader::new(root)));
    }

    pub(super) fn asset_path(&self, relative: &Path) -> AssetPath<'static> {
        AssetPath::from_path_buf(PathBuf::from(self.generation.to_string()).join(relative))
            .with_source(SOURCE)
    }
}

// Keep each old reader available for outstanding loads and their relative dependencies.
#[derive(Default, Clone)]
struct ProjectReader(Arc<RwLock<Vec<Arc<FileAssetReader>>>>);

impl ProjectReader {
    fn resolve<'a>(
        &self,
        path: &'a Path,
    ) -> Result<(Arc<FileAssetReader>, &'a Path), AssetReaderError> {
        let missing = || AssetReaderError::NotFound(path.to_owned());
        let mut parts = path.components();
        let generation: usize = parts
            .next()
            .and_then(|p| p.as_os_str().to_str())
            .and_then(|s| s.parse().ok())
            .ok_or_else(missing)?;
        let relative = parts.as_path();
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(missing());
        }
        let reader = self
            .0
            .read()
            .unwrap()
            .get(generation)
            .cloned()
            .ok_or_else(missing)?;
        Ok((reader, relative))
    }
}

impl AssetReader for ProjectReader {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let (reader, relative) = self.resolve(path)?;
        let mut bytes = Vec::new();
        reader.read(relative).await?.read_to_end(&mut bytes).await?;
        Ok(VecReader::new(bytes))
    }

    async fn read_meta<'a>(&'a self, path: &'a Path) -> Result<impl Reader + 'a, AssetReaderError> {
        let (reader, relative) = self.resolve(path)?;
        Ok(VecReader::new(reader.read_meta_bytes(relative).await?))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        let (reader, relative) = self.resolve(path)?;
        let prefix = PathBuf::from(path.components().next().unwrap().as_os_str());
        let entries = reader.read_directory(relative).await?;
        Ok(Box::new(entries.map(move |entry| prefix.join(entry))))
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        let (reader, relative) = self.resolve(path)?;
        reader.is_directory(relative).await
    }
}
