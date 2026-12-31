use crate::{
    document::{Codec, Library, Result},
    inspector::{Edit, Field},
    project,
    viewport::View,
};
use bevy::prelude::*;
use civic_client::VisualCatalog;
use civic_game::{LocalId, Placement, SceneRef, SolidBox, VisualKey};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize, Serialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Request {
    List {
        filter: Option<String>,
    },
    Inspect,
    Measure {
        path: String,
    },
    Open {
        key: String,
    },
    Select {
        path: String,
    },
    View {
        angle: Option<[f32; 2]>,
        camera: Option<CameraFrame>,
        solids: Option<bool>,
        review: Option<bool>,
    },
    Edit {
        revision: u64,
        changes: Vec<Change>,
    },
    Undo {
        revision: u64,
    },
    Redo {
        revision: u64,
    },
    Validate,
    Save {
        revision: u64,
    },
    Close,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CameraFrame {
    pub(super) center: [f32; 3],
    pub(super) span: f32,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Change {
    pub(super) id: String,
    #[serde(default)]
    pub(super) add_collider: bool,
    #[serde(default)]
    pub(super) remove_box: bool,
    pub(super) rename: Option<String>,
    pub(super) translation: Option<[f32; 3]>,
    pub(super) rotation_degrees: Option<[f32; 3]>,
    pub(super) scale: Option<[f32; 3]>,
    pub(super) offset: Option<[f32; 3]>,
    pub(super) half_size: Option<[f32; 3]>,
}

impl Change {
    fn apply(self, doc: &mut civic_game::SceneDocument, selection: &mut String) -> Result<()> {
        *selection = self.id;
        if self.remove_box {
            if self.add_collider || self.half_size.is_some() || self.offset.is_some() {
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
        if self.add_collider {
            Edit::AddCollider.apply(doc, selection)?;
        }
        let mut fields = Vec::new();
        let mut vector = |value: Option<[f32; 3]>, field: fn(usize) -> Field| {
            if let Some(axes) = value {
                for (i, v) in axes.into_iter().enumerate() {
                    fields.push((field(i), v.to_string()));
                }
            }
        };
        vector(self.translation, Field::Translation);
        vector(self.rotation_degrees, Field::Rotation);
        vector(self.scale, Field::Scale);
        vector(self.offset, Field::Offset);
        vector(self.half_size, Field::Half);
        if let Some(name) = self.rename {
            fields.push((Field::Id, name));
        }
        Edit::Fields(fields).apply(doc, selection)
    }
}

impl Request {
    pub(super) fn apply(
        self,
        lib: &mut Library,
        view: &mut View,
        codec: &Codec,
        visuals: &VisualCatalog,
    ) -> Result<Value> {
        match &self {
            Self::Edit { revision, .. }
            | Self::Undo { revision }
            | Self::Redo { revision }
            | Self::Save { revision }
                if *revision != lib.content_revision =>
            {
                return Err("Scene changed. Inspect before editing again.".into());
            }
            _ => {}
        }
        let mut result = json!({});
        match self {
            Self::List { filter } => {
                let filter = filter.unwrap_or_default().to_lowercase();
                result["keys"] = json!(
                    lib.files
                        .keys()
                        .filter(|k| k.to_lowercase().contains(&filter))
                        .collect::<Vec<_>>()
                );
            }
            Self::Inspect => {}
            Self::Measure { path } => {
                if !lib
                    .members
                    .iter()
                    .any(|m| m.path == path && lib.entity(m).contains::<VisualKey>())
                {
                    return Err(format!("Expected a visual entity at {path}"));
                }
                result["measure"] = json!(path);
            }
            Self::Open { key } => lib.open(&key)?,
            Self::Select { path } => {
                if !lib.members.iter().any(|m| m.path == path) {
                    return Err(format!("Unknown entity {path}"));
                }
                lib.selected = path;
                lib.scene_settings = false;
            }
            Self::View {
                angle,
                camera,
                solids,
                review,
            } => {
                if angle.is_some_and(|[yaw, pitch]| {
                    !yaw.is_finite() || !(-90.0..=90.0).contains(&pitch)
                }) {
                    return Err("Expected finite yaw and pitch between -90 and 90 degrees".into());
                }
                if let Some(frame) = camera {
                    if !(0.01..=100000.).contains(&frame.span)
                        || !Vec3::from(frame.center).is_finite()
                    {
                        return Err("Invalid camera center or span".into());
                    }
                    view.set_camera(frame.center.into(), frame.span);
                } else {
                    lib.frame = true;
                }
                if let Some([yaw, pitch]) = angle {
                    view.angle(yaw, pitch);
                }
                if let Some(enabled) = solids {
                    view.solids = enabled;
                }
                if let Some(enabled) = review {
                    view.review = enabled;
                }
            }
            Self::Edit { changes, .. } => {
                lib.edit(codec, |doc, selection| {
                    for change in changes {
                        change.apply(doc, selection)?;
                    }
                    Ok(())
                })?;
                lib.scene_settings = false;
            }
            Self::Undo { .. } => lib.history(codec, false)?,
            Self::Redo { .. } => lib.history(codec, true)?,
            Self::Save { .. } => {
                project::validate_scene(lib, visuals, &lib.active)?;
                result["saved"] = json!(lib.save(codec)?);
            }
            Self::Validate => {
                result["placements"] = json!(project::validate_scene(lib, visuals, &lib.active)?);
            }
            Self::Close => {
                if lib.files.values().any(|f| f.dirty()) {
                    return Err("Save or undo unsaved edits before closing".into());
                }
            }
        }
        Ok(result)
    }
}

pub(super) fn state(lib: &Library, mut result: Value) -> Value {
    result["scene"] = json!(lib.active);
    result["revision"] = json!(lib.content_revision);
    result["selected"] = json!(lib.selected);
    result["dirty"] = json!(lib.active().is_some_and(|f| f.dirty()));
    result["entities"] = Value::Array(
        lib.members
            .iter()
            .filter(|m| m.source == lib.active)
            .map(|m| {
                let e = lib.entity(m);
                let p = e.get::<Placement>().unwrap();
                let mut item = json!({"id":m.path,"translation":p.translation.to_array(),
            "rotation_degrees":p.rotation_degrees.to_array(),"scale":p.scale.to_array()});
                if let Some(s) = e.get::<SolidBox>() {
                    item["offset"] = json!(s.offset.to_array());
                    item["half_size"] = json!(s.half_size.to_array());
                }
                if let Some(v) = e.get::<VisualKey>() {
                    item["visual"] = json!(v.0);
                }
                if let Some(link) = e.get::<SceneRef>() {
                    item["link"] = json!(link.key);
                }
                item
            })
            .collect(),
    );
    result
}
