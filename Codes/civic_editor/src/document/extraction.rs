use super::{Codec, File, Library, Result};
use bevy::prelude::*;
use civic_game::{SceneGenerator, SceneInfo};
use std::{mem, path::Path};

impl Library {
    /// Replace selected local entities with a link to a new unsaved scene.
    pub fn extract(&mut self, codec: &Codec, path: &Path) -> Result<()> {
        use civic_game::{LocalId, Placement, SceneRef};
        let (key, path) = self.new_path(path)?;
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
            .remove::<SceneGenerator>();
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
            .push(mem::replace(&mut source.current, parent_text));
        source.redo.clear();
        source.doc = parent;
        self.members = members;
        self.selected = local;
        self.extraction_selection.clear();
        self.revision += 1;
        self.content_revision += 1;
        Ok(())
    }
}
