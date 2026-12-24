use super::{Codec, File, Library, Result};
use bevy::prelude::*;
use civic_game::{AssetManifest, SCENE_VERSION, SceneDocument, SceneInfo, scene_files};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
    process,
};

impl Codec<'_> {
    pub(crate) fn parse(&self, text: &str, path: &Path) -> Result<SceneDocument> {
        self.schema
            .deserialize(self.server, text, &path.display().to_string())
            .map_err(|e| e.to_string())
    }

    pub(super) fn read(&self, path: PathBuf) -> Result<File> {
        let original = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let doc = self.parse(&original, &path)?;
        let current = doc.serialize(self.schema).map_err(|e| e.to_string())?;
        Ok(File {
            path,
            doc,
            original,
            saved: current.clone(),
            current,
            undo: vec![],
            redo: vec![],
        })
    }
}

fn scene_directory(folder: &Path) -> Result<PathBuf> {
    if let Some(manifest) = AssetManifest::containing(folder)? {
        let scenes = manifest.path("scenes")?;
        if folder.starts_with(&scenes) {
            return Ok(scenes);
        }
    }
    Ok(folder.to_owned())
}

impl Library {
    pub fn load(&mut self, path: &Path, codec: &Codec) -> Result<()> {
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().ok_or("Invalid scene path")?
        };
        self.folder = scene_directory(folder)?;
        let library_root = &self.folder;
        let paths = scene_files(library_root)?;
        let mut first_error = None;
        let mut start = None;
        for path_in_library in paths {
            match codec.read(path_in_library) {
                Ok(file) => {
                    let key = file.doc.info().key.clone();
                    if self.files.contains_key(&key) {
                        return Err(format!("Duplicate scene key {key}"));
                    }
                    if file.path == path {
                        start = Some(key.clone());
                    }
                    self.files.insert(key, file);
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        if start.is_none() && !path.is_dir() {
            return Err(first_error
                .unwrap_or_else(|| format!("Expected a .scn.ron file at {}", path.display())));
        }
        if let Some(key) = start.or_else(|| self.files.first_key_value().map(|(k, _)| k.clone())) {
            self.open(&key)?;
        }
        if let Some(error) = first_error {
            return Err(error);
        }
        Ok(())
    }

    pub fn open_path(&mut self, codec: &Codec, path: &Path) -> Result<()> {
        let path = path.canonicalize().map_err(|e| e.to_string())?;
        if !path.to_string_lossy().ends_with(".scn.ron") {
            return Err("Choose a .scn.ron file".into());
        }
        if let Some((key, _)) = self
            .files
            .iter()
            .find(|(_, file)| file.path == path && file.dirty())
        {
            return self.open(&key.clone());
        }
        let file = codec.read(path.clone())?;
        let key = file.doc.info().key.clone();
        if self.files.get(&key).is_some_and(|old| old.path != path) {
            return Err(format!("Another file already owns {key}"));
        }
        let folder = path.parent().ok_or("Missing folder")?;
        // Index the scene library so links can cross category folders.
        if self.folder.as_os_str().is_empty() {
            self.folder = scene_directory(folder)?;
        }
        let library_root = &self.folder;
        let mut paths = scene_files(library_root)?;
        paths.retain(|sibling| sibling != &path);
        for sibling in paths {
            if let Ok(other) = codec.read(sibling)
                && other.doc.info().key != key
            {
                self.files
                    .entry(other.doc.info().key.clone())
                    .or_insert(other);
            }
        }
        self.check(&file.doc)?;
        if self
            .files
            .iter()
            .any(|(existing, old)| old.path == path && existing != &key)
        {
            return Err("The key on disk changed. Reopen the library.".into());
        }
        self.files.insert(key.clone(), file);
        self.open(&key)
    }

    pub(super) fn new_path<'a>(&self, path: &'a Path) -> Result<(&'a str, PathBuf)> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or("Enter a scene name")?;
        let key = name.strip_suffix(".scn.ron").unwrap_or(name);
        let folder = path
            .parent()
            .ok_or("Missing folder")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let path = folder.join(format!("{key}.scn.ron"));
        if path.exists()
            || self.files.contains_key(key)
            || self.files.values().any(|f| f.path == path)
        {
            return Err(format!("Scene key or path already exists for {key}"));
        }
        Ok((key, path))
    }

    pub fn create(&mut self, codec: &Codec, path: &Path) -> Result<()> {
        let (key, path) = self.new_path(path)?;
        let mut world = World::new();
        let metadata = world
            .spawn(SceneInfo {
                key: key.to_owned(),
                version: SCENE_VERSION,
            })
            .id();
        let ids = vec![metadata];
        let current = codec
            .schema
            .serialize(&world, ids)
            .map_err(|e| e.to_string())?;
        let doc = codec.parse(&current, &path)?;
        self.check(&doc)?;
        self.files.insert(
            key.to_owned(),
            File {
                path,
                doc,
                current,
                original: String::new(),
                saved: String::new(),
                undo: vec![],
                redo: vec![],
            },
        );
        self.open(key)
    }

    pub fn save_all(&mut self, codec: &Codec) -> Result<String> {
        let keys: Vec<_> = self
            .files
            .iter()
            .filter(|(_, file)| file.dirty())
            .map(|(key, _)| key.clone())
            .collect();
        for key in &keys {
            self.save_file(codec, key)?;
        }
        Ok(format!("Saved {} scenes", keys.len()))
    }

    pub fn save(&mut self, codec: &Codec) -> Result<String> {
        self.save_file(codec, &self.active.clone())
    }

    fn save_file(&mut self, codec: &Codec, key: &str) -> Result<String> {
        let file = self.files.get(key).ok_or("Open a scene first")?;
        let name = file.path.display().to_string();
        let name = name.trim_start_matches(r"\\?\");
        if !file.dirty() {
            return Ok(format!("No changes to {name}"));
        }
        self.check(&file.doc)?;
        let mut text = file.current.clone();
        if file.original.contains("\r\n") {
            text = text.replace('\n', "\r\n");
        }
        if file.original.is_empty() || file.original.ends_with('\n') {
            text.push_str(if file.original.ends_with("\r\n") {
                "\r\n"
            } else {
                "\n"
            });
        }
        let tmp = file
            .path
            .with_extension(format!("ron.{}.tmp", process::id()));
        let mut out = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        let result = (|| {
            out.write_all(text.as_bytes())
                .and_then(|_| out.sync_all())
                .map_err(|e| e.to_string())?;
            drop(out);
            if codec.read(tmp.clone())?.current != file.current {
                return Err("Scene failed read-back validation".into());
            }
            if file.original.is_empty() {
                // Publish the verified bytes atomically without replacing a newly created file.
                fs::hard_link(&tmp, &file.path)
                    .map_err(|e| format!("Could not create {name}: {e}"))?;
                let _ = fs::remove_file(&tmp);
                return Ok(());
            }
            if fs::read_to_string(&file.path).map_err(|e| e.to_string())? != file.original {
                return Err(format!("External edits detected. Kept {name} unchanged."));
            }
            fs::rename(&tmp, &file.path).map_err(|e| e.to_string())
        })();
        if let Err(error) = result {
            let _ = fs::remove_file(tmp);
            return Err(error);
        }
        let file = self.files.get_mut(key).unwrap();
        file.original = text;
        file.saved.clone_from(&file.current);
        Ok(format!("Saved {name}"))
    }
}
