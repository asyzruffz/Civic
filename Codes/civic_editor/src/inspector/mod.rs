//! Typed edits apply only to the active source. Linked members are read-only.
mod fields;
#[cfg(test)]
mod tests;

pub use fields::Field;

use crate::document::Result;
use bevy::prelude::*;
use civic_game::{
    InteractionPoint, LayoutGuide, LocalId, Placement, PlayerSpawn, SceneDialogue, SceneDocument,
    SceneLanding, SceneRef, Socket, SolidBox, SolidCapsule, SolidSphere, VisualKey,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InspectorMenu {
    #[default]
    Closed,
    Add,
    Visuals(usize),
    Scenes(usize),
}

#[derive(Clone, Debug)]
pub enum Edit {
    Fields(Vec<(Field, String)>),
    Transform(Placement),
    Duplicate,
    Delete,
    New(Option<String>),
    Guide(Option<LayoutGuide>),
    ToggleSpawn,
    ToggleBox,
    ToggleCapsule,
    ToggleSphere,
    AddBox,
    AddCapsule,
    AddSphere,
    RemoveVisual,
    RemoveLink,
    ToggleSocket,
    ToggleInteraction,
    ToggleDialogue,
    AddMessage,
    RemoveMessage(usize),
    ToggleLanding,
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
        if matches!(self, Self::AddBox | Self::AddCapsule | Self::AddSphere) {
            let pose = *doc.world.get::<Placement>(id).unwrap();
            *selection = unique(doc, "collider");
            let shape = SolidBox {
                offset: Vec3::Y * 0.5,
                half_size: Vec3::splat(0.5),
            };
            let mut part = doc.world.spawn((LocalId(selection.clone()), pose));
            if matches!(self, Self::AddSphere) {
                part.insert(SolidSphere {
                    offset: Vec3::Y * 0.5,
                    radius: 0.5,
                });
            } else if matches!(self, Self::AddCapsule) {
                part.insert(SolidCapsule {
                    offset: Vec3::Y * 0.5,
                    radius: 0.5,
                    half_segment: 0.5,
                });
            } else {
                part.insert(shape);
            }
            doc.entities.push(part.id());
            return Ok(());
        }
        if matches!(self, Self::Duplicate) {
            let mut pose = *doc.world.get::<Placement>(id).unwrap();
            pose.translation.x += 3.;
            *selection = unique(doc, selection);
            // The isolated document has only authored components and a non-cloneable file ID.
            // Bevy copies new component types automatically and serialization assigns a fresh ID.
            let copy = doc.world.entity_mut(id).clone_and_spawn();
            doc.world
                .entity_mut(copy)
                .insert((LocalId(selection.clone()), pose));
            doc.entities.push(copy);
            return Ok(());
        }
        let mut entity = doc.world.entity_mut(id);
        match self {
            Self::Fields(fields) => {
                for (field, value) in fields {
                    field.write(&mut entity, value, selection)?;
                }
            }
            Self::Transform(pose) => {
                entity.insert(pose);
            }
            Self::Guide(Some(guide)) => {
                entity.insert(guide);
            }
            Self::Guide(None) => {
                entity.remove::<LayoutGuide>();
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
            Self::ToggleCapsule => toggle(
                &mut entity,
                SolidCapsule {
                    offset: Vec3::Y * 0.5,
                    radius: 0.5,
                    half_segment: 0.5,
                },
            ),
            Self::ToggleSphere => toggle(
                &mut entity,
                SolidSphere {
                    offset: Vec3::Y * 0.5,
                    radius: 0.5,
                },
            ),
            Self::RemoveVisual => {
                entity.remove::<VisualKey>();
            }
            Self::RemoveLink => {
                entity.remove::<SceneRef>();
            }
            Self::ToggleSocket => toggle(
                &mut entity,
                Socket {
                    kind: "generic".into(),
                },
            ),
            Self::ToggleInteraction => toggle(
                &mut entity,
                InteractionPoint {
                    range: 2.5,
                    dialogue: selection.clone(),
                },
            ),
            Self::ToggleDialogue => toggle(
                &mut entity,
                SceneDialogue {
                    range: 2.5,
                    speaker: None,
                    messages: vec!["Hello!".into()],
                },
            ),
            Self::AddMessage => {
                entity
                    .get_mut::<SceneDialogue>()
                    .ok_or("Add dialogue first")?
                    .messages
                    .push("New message".into());
            }
            Self::RemoveMessage(index) => {
                let mut dialogue = entity
                    .get_mut::<SceneDialogue>()
                    .ok_or("Add dialogue first")?;
                if index >= dialogue.messages.len() || dialogue.messages.len() <= 1 {
                    return Err("Dialogue needs at least one message".into());
                }
                dialogue.messages.remove(index);
            }
            Self::ToggleLanding => toggle(
                &mut entity,
                SceneLanding {
                    half_width: 1.,
                    back_z: -1.,
                    platform_front_z: 0.,
                    ramp_end_z: 2.,
                    height: 0.5,
                },
            ),
            Self::New(_) | Self::Duplicate | Self::AddBox | Self::AddCapsule | Self::AddSphere => {
                unreachable!()
            }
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
