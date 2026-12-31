//! Atomic local placement, layout and collider edits shared by mailbox clients.
use crate::{
    document::Result,
    inspector::{Edit, Field},
};
use bevy::prelude::*;
use civic_game::{
    LayoutGuide, LayoutRole, LocalId, Placement, SolidBox, SolidCapsule, SolidSphere,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, clap::ValueEnum, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GuideChoice {
    Reserve,
    Reference,
    Along,
    Across,
    Permit,
    Footprint,
    None,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    pub(super) id: String,
    pub(super) place: Option<String>,
    #[serde(default)]
    pub(super) new: bool,
    pub(super) link: Option<String>,
    #[serde(default)]
    pub(super) delete: bool,
    pub(super) guide: Option<GuideChoice>,
    pub(super) group: Option<String>,
    pub(super) relative_to: Option<String>,
    pub(super) move_by: Option<[f32; 3]>,
    #[serde(default)]
    pub(super) add_box: bool,
    #[serde(default)]
    pub(super) add_capsule: bool,
    #[serde(default)]
    pub(super) add_sphere: bool,
    #[serde(default)]
    pub(super) remove_box: bool,
    #[serde(default)]
    pub(super) remove_capsule: bool,
    #[serde(default)]
    pub(super) remove_sphere: bool,
    pub(super) rename: Option<String>,
    pub(super) translation: Option<[f32; 3]>,
    pub(super) rotation_degrees: Option<[f32; 3]>,
    pub(super) scale: Option<[f32; 3]>,
    pub(super) offset: Option<[f32; 3]>,
    pub(super) half_size: Option<[f32; 3]>,
    pub(super) radius: Option<f32>,
    pub(super) half_segment: Option<f32>,
}

impl Change {
    pub(super) fn apply(
        self,
        doc: &mut civic_game::SceneDocument,
        selection: &mut String,
    ) -> Result<()> {
        *selection = self.id;
        if self.delete {
            return Edit::Delete.apply(doc, selection);
        }
        if self.new || self.place.is_some() {
            let name = selection.clone();
            Edit::New(self.place).apply(doc, selection)?;
            Edit::Fields(vec![(Field::Id, name)]).apply(doc, selection)?;
        }
        if self.remove_box {
            if self.add_box || self.half_size.is_some() || self.offset.is_some() {
                return Err("Cannot add or resize a box during removal".into());
            }
            if !doc.entities.iter().any(|&id| {
                doc.world
                    .get::<LocalId>(id)
                    .is_some_and(|v| v.0 == *selection)
                    && doc.world.get::<SolidBox>(id).is_some()
            }) {
                return Err("Expected a local entity with a solid box".into());
            }
            Edit::ToggleBox.apply(doc, selection)?;
        }
        if self.add_box {
            Edit::AddBox.apply(doc, selection)?;
        }
        if self.add_capsule {
            Edit::AddCapsule.apply(doc, selection)?;
        }
        if self.add_sphere {
            Edit::AddSphere.apply(doc, selection)?;
        }
        if self.remove_capsule {
            if !doc.entities.iter().any(|&id| {
                doc.world
                    .get::<LocalId>(id)
                    .is_some_and(|v| v.0 == *selection)
                    && doc.world.get::<SolidCapsule>(id).is_some()
            }) {
                return Err("Expected a local entity with a solid capsule".into());
            }
            Edit::ToggleCapsule.apply(doc, selection)?;
        }
        if self.remove_sphere {
            if !doc.entities.iter().any(|&id| {
                doc.world
                    .get::<LocalId>(id)
                    .is_some_and(|v| v.0 == *selection)
                    && doc.world.get::<SolidSphere>(id).is_some()
            }) {
                return Err("Expected a local entity with a solid sphere".into());
            }
            Edit::ToggleSphere.apply(doc, selection)?;
        }
        if let Some(choice) = self.guide {
            let role = match choice {
                GuideChoice::Reserve => Some(LayoutRole::Reserve),
                GuideChoice::Reference => Some(LayoutRole::Reference),
                GuideChoice::Along => Some(LayoutRole::Along),
                GuideChoice::Across => Some(LayoutRole::Across),
                GuideChoice::Permit => Some(LayoutRole::Permit),
                GuideChoice::Footprint => Some(LayoutRole::Footprint),
                GuideChoice::None => None,
            };
            Edit::Guide(role.map(|role| LayoutGuide {
                role,
                group: self.group.unwrap_or_else(|| "default".into()),
            }))
            .apply(doc, selection)?;
        }
        let pose = |name: &str| {
            doc.entities
                .iter()
                .find_map(|&id| {
                    let e = doc.world.entity(id);
                    (e.get::<LocalId>()?.0 == name).then(|| *e.get::<Placement>().unwrap())
                })
                .ok_or_else(|| format!("Unknown local placement {name}"))
        };
        let mut position = self.translation;
        let mut angles = self.rotation_degrees;
        if let Some(name) = self.relative_to {
            let anchor = pose(&name)?.transform();
            position = Some(
                (anchor.translation + anchor.rotation * Vec3::from(position.unwrap_or_default()))
                    .to_array(),
            );
            let offset = Placement {
                rotation_degrees: angles.unwrap_or_default().into(),
                ..default()
            };
            let (y, x, z) = (anchor.rotation * offset.transform().rotation).to_euler(EulerRot::YXZ);
            angles = Some([x, y, z].map(f32::to_degrees));
        }
        if let Some(delta) = self.move_by {
            position = Some((pose(selection)?.translation + Vec3::from(delta)).to_array());
        }
        let mut fields = Vec::new();
        let mut vector = |value: Option<[f32; 3]>, field: fn(usize) -> Field| {
            if let Some(axes) = value {
                for (i, v) in axes.into_iter().enumerate() {
                    fields.push((field(i), v.to_string()));
                }
            }
        };
        vector(position, Field::Translation);
        vector(angles, Field::Rotation);
        vector(self.scale, Field::Scale);
        let has_capsule = doc.entities.iter().any(|&id| {
            doc.world
                .get::<LocalId>(id)
                .is_some_and(|v| v.0 == *selection)
                && doc.world.get::<SolidCapsule>(id).is_some()
        });
        let has_sphere = doc.entities.iter().any(|&id| {
            doc.world
                .get::<LocalId>(id)
                .is_some_and(|v| v.0 == *selection)
                && doc.world.get::<SolidSphere>(id).is_some()
        });
        vector(
            self.offset,
            if has_sphere {
                Field::SphereOffset
            } else if has_capsule {
                Field::CapsuleOffset
            } else {
                Field::Offset
            },
        );
        vector(self.half_size, Field::Half);
        if let Some(v) = self.radius {
            fields.push((
                if has_sphere {
                    Field::SphereRadius
                } else {
                    Field::CapsuleRadius
                },
                v.to_string(),
            ));
        }
        if let Some(v) = self.half_segment {
            fields.push((Field::CapsuleHalfSegment, v.to_string()));
        }
        if let Some(key) = self.link {
            fields.push((Field::Link, key));
        }
        if let Some(name) = self.rename {
            fields.push((Field::Id, name));
        }
        Edit::Fields(fields).apply(doc, selection)
    }
}
