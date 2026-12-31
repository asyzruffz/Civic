use super::edits::Change;
use crate::{
    document::{Codec, Library, Result},
    layout::Report,
    project,
    viewport::View,
};
use bevy::prelude::*;
use civic_client::VisualCatalog;
use civic_game::{
    LayoutGuide, Placement, SceneRef, SolidBox, SolidCapsule, SolidSphere, VisualKey,
};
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
    New {
        key: String,
        revision: u64,
    },
    Extract {
        key: String,
        ids: Vec<String>,
        revision: u64,
    },
    Select {
        path: String,
    },
    Layout {
        camera: Option<CameraFrame>,
        focus: Option<String>,
    },
    View {
        angle: Option<[f32; 2]>,
        camera: Option<CameraFrame>,
        focus: Option<String>,
        #[serde(default)]
        layout: bool,
        solids: Option<bool>,
        review: Option<bool>,
    },
    Edit {
        revision: u64,
        changes: Vec<Change>,
        check_in: Option<String>,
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
        #[serde(default)]
        require_clear: bool,
    },
    Close,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CameraFrame {
    pub(super) center: [f32; 3],
    pub(super) span: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) depth: Option<f32>,
}

fn frame(
    lib: &Library,
    view: &mut View,
    camera: Option<CameraFrame>,
    focus: Option<String>,
) -> Result<Option<(Vec3, f32)>> {
    let Some(camera) = camera else {
        if focus.is_some() {
            return Err("Expected a span for focus".into());
        }
        return Ok(None);
    };
    let center = match focus {
        Some(path) => lib
            .members
            .iter()
            .find(|m| m.path == path)
            .ok_or_else(|| format!("Unknown entity {path}"))?
            .pose
            .translation(),
        None => Vec3::from(camera.center),
    };
    if !(0.01..=100000.).contains(&camera.span)
        || !center.is_finite()
        || camera
            .depth
            .is_some_and(|depth| !(0.01..=100000.).contains(&depth))
    {
        return Err("Invalid camera center, span or depth".into());
    }
    view.set_camera(center, camera.span);
    view.depth = camera.depth;
    Ok(Some((center, camera.span)))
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
            | Self::New { revision, .. }
            | Self::Extract { revision, .. }
            | Self::Undo { revision }
            | Self::Redo { revision }
            | Self::Save { revision, .. }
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
            Self::New { key, .. } => {
                let path = scene_path(lib, &key)?;
                lib.create(codec, &path)?;
            }
            Self::Extract { key, ids, .. } => {
                let path = scene_path(lib, &key)?;
                let selection =
                    std::mem::replace(&mut lib.extraction_selection, ids.into_iter().collect());
                if let Err(e) = lib.extract(codec, &path) {
                    lib.extraction_selection = selection;
                    return Err(e);
                }
                result["extracted"] = json!(key);
            }
            Self::Select { path } => {
                if !lib.members.iter().any(|m| m.path == path) {
                    return Err(format!("Unknown entity {path}"));
                }
                lib.selected = path;
                lib.scene_settings = false;
            }
            Self::Layout { camera, focus } => {
                let report = Report::inspect(lib, None)?;
                let area = frame(lib, view, camera, focus)?;
                result["layout"] = report.summary(area);
                view.layout = true;
                view.review = true;
                view.solids = false;
                view.angle(0., 90.);
                lib.frame = area.is_none();
            }
            Self::View {
                angle,
                camera,
                focus,
                layout,
                solids,
                review,
            } => {
                if angle.is_some_and(|[yaw, pitch]| {
                    !yaw.is_finite() || !(-90.0..=90.0).contains(&pitch)
                }) {
                    return Err("Expected finite yaw and pitch between -90 and 90 degrees".into());
                }
                let area = frame(lib, view, camera, focus)?;
                view.layout = layout;
                lib.frame = area.is_none();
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
            Self::Edit {
                changes, check_in, ..
            } => {
                lib.edit_checked(codec, check_in.as_deref(), |doc, selection| {
                    for change in changes {
                        change.apply(doc, selection)?;
                    }
                    Ok(())
                })?;
                lib.scene_settings = false;
            }
            Self::Undo { .. } => lib.history(codec, false)?,
            Self::Redo { .. } => lib.history(codec, true)?,
            Self::Save { require_clear, .. } => {
                project::validate_scene(lib, visuals, &lib.active)?;
                if require_clear {
                    Report::inspect(lib, None)?.require_clear()?;
                }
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

fn scene_path(lib: &Library, key: &str) -> Result<std::path::PathBuf> {
    if !civic_game::valid_key(key)
        || key.starts_with('.')
        || key.ends_with('.')
        || lib.folder.as_os_str().is_empty()
    {
        return Err("Expected a local scene key in an open project".into());
    }
    Ok(lib.folder.join(format!("{key}.scn.ron")))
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
                if let Some(s) = e.get::<SolidCapsule>() {
                    item["offset"] = json!(s.offset.to_array());
                    item["radius"] = json!(s.radius);
                    item["half_segment"] = json!(s.half_segment);
                }
                if let Some(s) = e.get::<SolidSphere>() {
                    item["offset"] = json!(s.offset.to_array());
                    item["radius"] = json!(s.radius);
                    item["shape"] = json!("sphere");
                }
                if let Some(v) = e.get::<VisualKey>() {
                    item["visual"] = json!(v.0);
                }
                if let Some(link) = e.get::<SceneRef>() {
                    item["link"] = json!(link.key);
                }
                if let Some(guide) = e.get::<LayoutGuide>() {
                    item["guide"] = json!(format!("{:?}", guide.role).to_lowercase());
                    item["group"] = json!(guide.group);
                }
                item
            })
            .collect(),
    );
    result
}
