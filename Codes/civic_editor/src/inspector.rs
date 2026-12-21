//! Typed edits apply only to the active source. Linked members are read-only.
use crate::document::Result;
use bevy::prelude::*;
use civic_game::{
    InteractionPoint, LocalId, Placement, PlayerSpawn, SceneDialogue, SceneDocument, SceneLanding,
    SceneRef, Socket, SolidBox, VisualKey,
};

#[derive(Clone, Copy, Debug)]
pub enum Field {
    Id,
    Translation(usize),
    Rotation(usize),
    Scale(usize),
    Offset(usize),
    Half(usize),
    Visual,
    Link,
    Socket,
    Range,
    Dialogue,
}

#[derive(Clone, Debug)]
pub enum Edit {
    Fields(Vec<(Field, String)>),
    Transform(Placement),
    Duplicate,
    Delete,
    New(Option<String>),
    ToggleSpawn,
    ToggleBox,
    ToggleVisual,
    ToggleSocket,
    ToggleInteraction,
}

fn unique(doc: &SceneDocument, base: &str) -> String {
    for i in 1.. {
        let candidate = format!("{base}-{i:02}");
        if !doc.entities.iter().any(|&id| {
            doc.world
                .get::<LocalId>(id)
                .is_some_and(|v| v.0 == candidate)
        }) {
            return candidate;
        }
    }
    unreachable!()
}

impl Edit {
    pub fn apply(self, doc: &mut SceneDocument, selection: &mut String) -> Result<()> {
        if let Self::New(key) = self {
            *selection = unique(
                doc,
                key.as_deref()
                    .and_then(|k| k.split('.').next_back())
                    .unwrap_or("entity"),
            );
            let mut entity = doc
                .world
                .spawn((LocalId(selection.clone()), Placement::default()));
            if let Some(key) = key {
                entity.insert(SceneRef { key });
            }
            doc.entities.push(entity.id());
            return Ok(());
        }
        let id = doc
            .entities
            .iter()
            .copied()
            .find(|&id| {
                doc.world
                    .get::<LocalId>(id)
                    .is_some_and(|v| v.0 == *selection)
            })
            .ok_or("Select a local entity to edit")?;
        if matches!(self, Self::Duplicate) {
            let source = doc.world.entity(id);
            let mut pose = *source.get::<Placement>().unwrap();
            pose.translation.x += 3.;
            *selection = unique(doc, selection);
            let copies = (
                source.get::<SceneRef>().cloned(),
                source.get::<VisualKey>().cloned(),
                source.get::<Socket>().cloned(),
                source.get::<InteractionPoint>().cloned(),
                source.get::<SolidBox>().copied(),
                source.contains::<PlayerSpawn>(),
                source.get::<SceneDialogue>().cloned(),
                source.get::<SceneLanding>().copied(),
            );
            let mut entity = doc.world.spawn((LocalId(selection.clone()), pose));
            if let Some(v) = copies.0 {
                entity.insert(v);
            }
            if let Some(v) = copies.1 {
                entity.insert(v);
            }
            if let Some(v) = copies.2 {
                entity.insert(v);
            }
            if let Some(v) = copies.3 {
                entity.insert(v);
            }
            if let Some(v) = copies.4 {
                entity.insert(v);
            }
            if copies.5 {
                entity.insert(PlayerSpawn);
            }
            if let Some(v) = copies.6 {
                entity.insert(v);
            }
            if let Some(v) = copies.7 {
                entity.insert(v);
            }
            doc.entities.push(entity.id());
            return Ok(());
        }
        let mut entity = doc.world.entity_mut(id);
        match self {
            Self::Fields(fields) => {
                for (field, value) in fields {
                    let number = || {
                        value
                            .parse::<f32>()
                            .map_err(|_| format!("{field:?} requires a number"))
                    };
                    match field {
                        Field::Id => {
                            entity.get_mut::<LocalId>().unwrap().0 = value.clone();
                            *selection = value;
                        }
                        Field::Translation(i) => {
                            entity.get_mut::<Placement>().unwrap().translation[i] = number()?
                        }
                        Field::Rotation(i) => {
                            entity.get_mut::<Placement>().unwrap().rotation_degrees[i] = number()?
                        }
                        Field::Scale(i) => {
                            entity.get_mut::<Placement>().unwrap().scale[i] = number()?
                        }
                        Field::Offset(i) => {
                            entity.get_mut::<SolidBox>().unwrap().offset[i] = number()?
                        }
                        Field::Half(i) => {
                            entity.get_mut::<SolidBox>().unwrap().half_size[i] = number()?
                        }
                        Field::Visual => entity.get_mut::<VisualKey>().unwrap().0 = value,
                        Field::Link => entity.get_mut::<SceneRef>().unwrap().key = value,
                        Field::Socket => entity.get_mut::<Socket>().unwrap().kind = value,
                        Field::Range => {
                            entity.get_mut::<InteractionPoint>().unwrap().range = number()?
                        }
                        Field::Dialogue => {
                            entity.get_mut::<InteractionPoint>().unwrap().dialogue = value
                        }
                    }
                }
            }
            Self::Transform(pose) => {
                entity.insert(pose);
            }
            Self::Delete => {
                entity.despawn();
                doc.entities.retain(|e| *e != id);
                selection.clear();
            }
            Self::ToggleSpawn => toggle(&mut entity, PlayerSpawn),
            Self::ToggleBox => toggle(
                &mut entity,
                SolidBox {
                    offset: Vec3::Y * 0.5,
                    half_size: Vec3::splat(0.5),
                },
            ),
            Self::ToggleVisual => toggle(&mut entity, VisualKey("props.counter".into())),
            Self::ToggleSocket => toggle(
                &mut entity,
                Socket {
                    kind: "resident".into(),
                },
            ),
            Self::ToggleInteraction => toggle(
                &mut entity,
                InteractionPoint {
                    range: 2.5,
                    dialogue: "dialogue.default".into(),
                },
            ),
            Self::New(_) | Self::Duplicate => unreachable!(),
        }
        Ok(())
    }
}

fn toggle<T: Component>(entity: &mut EntityWorldMut, value: T) {
    if entity.contains::<T>() {
        entity.remove::<T>();
    } else {
        entity.insert(value);
    }
}
