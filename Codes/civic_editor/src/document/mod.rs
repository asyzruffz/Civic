//! An editable world per source file, with validated text snapshots for undo.
mod extraction;
mod files;

use crate::{generation::Generator, generation::restore, inspector::InspectorMenu};
use bevy::prelude::*;
use civic_game::{SceneDocument, SceneMember, SceneSchema, compile_scene_graph};
use std::{
    collections::{BTreeMap, BTreeSet},
    mem,
    path::PathBuf,
    result,
};

pub type Result<T> = result::Result<T, String>;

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

impl Library {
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
        let root = self.folder.clone();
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
        restore(self);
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
        compile_scene_graph(candidate, lookup)?;
        Ok(members)
    }

    pub fn edit(
        &mut self,
        codec: &Codec,
        change: impl FnOnce(&mut SceneDocument, &mut String) -> Result<()>,
    ) -> Result<()> {
        self.edit_checked(codec, None, change)
    }

    pub fn edit_checked(
        &mut self,
        codec: &Codec,
        check_in: Option<&str>,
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
        let members = self.check(&doc)?;
        if let Some(root) = check_in {
            crate::layout::Report::guard(self, root, &doc)?;
        }
        self.members = members;
        let file = self.files.get_mut(&self.active).unwrap();
        file.undo.push(mem::replace(&mut file.current, text));
        if file.undo.len() > 100 {
            file.undo.remove(0);
        }
        file.redo.clear();
        file.doc = doc;
        self.generator.preview.clear();
        self.generator.diagnostics.clear();
        restore(self);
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
        to.push(mem::replace(&mut file.current, from.pop().unwrap()));
        file.doc = doc;
        self.generator.preview.clear();
        self.generator.diagnostics.clear();
        restore(self);
        if self.member().is_none() {
            self.selected.clear();
        }
        self.revision += 1;
        self.content_revision += 1;
        Ok(())
    }
}
