//! An editable world per source file, with validated text snapshots for undo.
use bevy::prelude::*;
use civic_game::{SCENE_VERSION, SceneDocument, SceneInfo, SceneMember, SceneSchema};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use crate::{generation::Generator, inspector::InspectorMenu};

pub type Result<T> = std::result::Result<T, String>;

pub struct File {
    pub path: PathBuf,
    pub doc: SceneDocument,
    original: String,
    saved: String,
    current: String,
    undo: Vec<String>,
    redo: Vec<String>,
}

impl File {
    pub fn dirty(&self) -> bool {
        self.current != self.saved
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DialogKind {
    New,
    Extract,
    Open,
    AssetRoot,
}

pub struct FileDialog {
    pub kind: DialogKind,
    pub folder: PathBuf,
    pub page: usize,
    pub text: String,
}

#[derive(Resource, Default)]
pub struct Library {
    pub files: BTreeMap<String, File>,
    pub active: String,
    pub selected: String,
    pub extraction_selection: BTreeSet<String>,
    pub members: Vec<SceneMember>,
    pub status: String,
    pub problem: bool,
    pub revision: u64,
    pub content_revision: u64,
    pub dialog: Option<FileDialog>,
    pub folder: PathBuf,
    pub frame: bool,
    pub confirm_close: bool,
    pub generator: Generator,
    pub inspector_menu: InspectorMenu,
    pub expanded: BTreeSet<String>,
    pub expanded_folders: BTreeSet<PathBuf>,
    pub scene_settings: bool,
    pub startup: String,
}

pub struct Codec<'a> {
    pub schema: &'a SceneSchema,
    pub server: &'a AssetServer,
}

impl Codec<'_> {
    pub(crate) fn parse(&self, text: &str, path: &Path) -> Result<SceneDocument> {
        self.schema
            .deserialize(self.server, text, &path.display().to_string())
            .map_err(|e| e.to_string())
    }

    fn read(&self, path: PathBuf) -> Result<File> {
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

pub fn scene_directory(folder: &Path) -> &Path {
    folder
        .ancestors()
        .find(|p| p.file_name().is_some_and(|name| name == "Scenes"))
        .unwrap_or(folder)
}

impl Library {
    /// Replace selected local entities with a link to a new unsaved scene.
    pub fn extract(&mut self, codec: &Codec, path: &Path) -> Result<()> {
        use civic_game::{LocalId, Placement, SceneRef};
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
        let source = self.active().ok_or("Open a scene first")?;
        let mut parent = codec.parse(&source.current, &source.path)?;
        let chosen = parent
            .entities
            .iter()
            .copied()
            .filter(|id| {
                parent
                    .world
                    .get::<LocalId>(*id)
                    .is_some_and(|v| self.extraction_selection.contains(&v.0))
            })
            .collect::<Vec<_>>();
        if chosen.is_empty() || chosen.len() != self.extraction_selection.len() {
            return Err("Select local entities to extract".into());
        }
        let pivot = parent
            .world
            .get::<Placement>(chosen[0])
            .unwrap()
            .translation;
        let mut child = codec.parse(&source.current, &source.path)?;
        child
            .world
            .get_mut::<SceneInfo>(child.metadata)
            .unwrap()
            .key = key.to_owned();
        child
            .world
            .entity_mut(child.metadata)
            .remove::<civic_game::SceneGenerator>();
        child.entities.retain(|id| {
            child
                .world
                .get::<LocalId>(*id)
                .is_some_and(|v| self.extraction_selection.contains(&v.0))
        });
        for &id in &child.entities {
            child.world.get_mut::<Placement>(id).unwrap().translation -= pivot;
        }
        let child_text = child.serialize(codec.schema).map_err(|e| e.to_string())?;
        let child = codec.parse(&child_text, &path)?;
        self.check(&child)?;
        for id in chosen {
            parent.world.despawn(id);
            parent.entities.retain(|e| *e != id);
        }
        let base = key.rsplit('.').next().unwrap_or("scene");
        let mut local = base.to_owned();
        let mut n = 1;
        while parent.entities.iter().any(|id| {
            parent
                .world
                .get::<LocalId>(*id)
                .is_some_and(|v| v.0 == local)
        }) {
            local = format!("{base}-{n:02}");
            n += 1;
        }
        let linked = parent
            .world
            .spawn((
                LocalId(local.clone()),
                Placement {
                    translation: pivot,
                    ..default()
                },
                SceneRef {
                    key: key.to_owned(),
                },
            ))
            .id();
        parent.entities.push(linked);
        let parent_text = parent.serialize(codec.schema).map_err(|e| e.to_string())?;
        let parent = codec.parse(&parent_text, &source.path)?;
        let members = parent
            .compose(|k| {
                if k == key {
                    Some(&child)
                } else {
                    self.files.get(k).map(|f| &f.doc)
                }
            })
            .map_err(|e| e.to_string())?;
        self.files.insert(
            key.to_owned(),
            File {
                path,
                doc: child,
                current: child_text,
                original: String::new(),
                saved: String::new(),
                undo: vec![],
                redo: vec![],
            },
        );
        let source = self.files.get_mut(&self.active).unwrap();
        source
            .undo
            .push(std::mem::replace(&mut source.current, parent_text));
        source.redo.clear();
        source.doc = parent;
        self.members = members;
        self.selected = local;
        self.extraction_selection.clear();
        self.revision += 1;
        self.content_revision += 1;
        Ok(())
    }

    pub fn load(&mut self, path: &Path, codec: &Codec) -> Result<()> {
        let folder = if path.is_dir() {
            path
        } else {
            path.parent().ok_or("Invalid scene path")?
        };
        self.folder = folder.to_owned();
        let library_root = scene_directory(folder);
        let paths = civic_game::scene_files(library_root)?;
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
        let library_root = scene_directory(folder);
        let mut paths = civic_game::scene_files(library_root)?;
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

    pub fn create(&mut self, codec: &Codec, path: &Path) -> Result<()> {
        let name = path
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or("Enter a file name")?;
        let key = name.strip_suffix(".scn.ron").unwrap_or(name);
        let folder = path
            .parent()
            .ok_or("Missing folder")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        let path = folder.join(format!("{key}.scn.ron"));
        if self.files.contains_key(key)
            || path.exists()
            || self.files.values().any(|file| file.path == path)
        {
            return Err(format!("Scene key or path already exists for {key}"));
        }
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

    pub fn active(&self) -> Option<&File> {
        self.files.get(&self.active)
    }

    pub fn member(&self) -> Option<&SceneMember> {
        self.members.iter().find(|m| m.path == self.selected)
    }

    pub fn entity(&self, member: &SceneMember) -> EntityRef<'_> {
        self.files[&member.source].doc.world.entity(member.entity)
    }

    pub fn note(&mut self, result: Result<String>) {
        self.problem = result.is_err();
        self.status = result.unwrap_or_else(|e| e);
        self.revision += 1;
    }

    pub fn open(&mut self, key: &str) -> Result<()> {
        let file = self
            .files
            .get(key)
            .ok_or_else(|| format!("Unknown scene {key}"))?;
        let members = self.check(&file.doc)?;
        let root = scene_directory(&self.folder).to_owned();
        let mut folder = file.path.parent();
        while let Some(path) = folder.filter(|path| *path != root && path.starts_with(&root)) {
            self.expanded_folders.insert(path.to_owned());
            folder = path.parent();
        }
        self.selected = members.first().map(|m| m.path.clone()).unwrap_or_default();
        self.active = key.to_string();
        self.expanded.clear();
        self.scene_settings = false;
        self.inspector_menu = default();
        self.extraction_selection.clear();
        self.members = members;
        crate::generation::restore(self);
        self.revision += 1;
        self.content_revision += 1;
        self.frame = true;
        Ok(())
    }

    pub fn check(&self, candidate: &SceneDocument) -> Result<Vec<SceneMember>> {
        let lookup = |key: &str| {
            if key == candidate.info().key {
                Some(candidate)
            } else {
                self.files.get(key).map(|file| &file.doc)
            }
        };
        let members = candidate
            .compose(|k| self.files.get(k).map(|f| &f.doc))
            .map_err(|e| e.to_string())?;
        civic_game::compile_scene_graph(candidate, lookup)?;
        Ok(members)
    }

    pub fn edit(
        &mut self,
        codec: &Codec,
        change: impl FnOnce(&mut SceneDocument, &mut String) -> Result<()>,
    ) -> Result<()> {
        let file = self.active().ok_or("Open a scene first")?;
        let mut doc = codec.parse(&file.current, &file.path)?;
        let mut selected = self.selected.clone();
        change(&mut doc, &mut selected)?;
        let text = doc.serialize(codec.schema).map_err(|e| e.to_string())?;
        if text == file.current {
            return Ok(());
        }
        // Read back newly allocated file keys, including duplicates and inserted links.
        let doc = codec.parse(&text, &file.path)?;
        self.members = self.check(&doc)?;
        let file = self.files.get_mut(&self.active).unwrap();
        file.undo.push(std::mem::replace(&mut file.current, text));
        if file.undo.len() > 100 {
            file.undo.remove(0);
        }
        file.redo.clear();
        file.doc = doc;
        self.generator.preview.clear();
        self.generator.diagnostics.clear();
        crate::generation::restore(self);
        if selected != self.selected
            && !self.members.iter().any(|item| item.path == self.selected)
            && self.extraction_selection.remove(&self.selected)
            && !selected.is_empty()
        {
            self.extraction_selection.insert(selected.clone());
        }
        self.selected = selected;
        self.revision += 1;
        self.content_revision += 1;
        Ok(())
    }

    pub fn history(&mut self, codec: &Codec, redo: bool) -> Result<()> {
        let file = self.active().ok_or("Open a scene first")?;
        let stack = if redo { &file.redo } else { &file.undo };
        let text = stack.last().ok_or("No further edits")?;
        let doc = codec.parse(text, &file.path)?;
        self.members = self.check(&doc)?;
        let file = self.files.get_mut(&self.active).unwrap();
        let (from, to) = if redo {
            (&mut file.redo, &mut file.undo)
        } else {
            (&mut file.undo, &mut file.redo)
        };
        to.push(std::mem::replace(&mut file.current, from.pop().unwrap()));
        file.doc = doc;
        self.generator.preview.clear();
        self.generator.diagnostics.clear();
        crate::generation::restore(self);
        if self.member().is_none() {
            self.selected.clear();
        }
        self.revision += 1;
        self.content_revision += 1;
        Ok(())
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
            .with_extension(format!("ron.{}.tmp", std::process::id()));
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
