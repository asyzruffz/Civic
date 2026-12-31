//! Examine authored and generated placements in world space, retaining their source paths.
mod conflicts;
mod geometry;
#[cfg(test)]
mod tests;

use crate::document::{Library, Result};
use bevy::prelude::*;
use civic_game::{
    AreaBox, LayoutGuide, LayoutRole, Placement, SceneDocument, SceneRef, SolidBox, SolidCapsule,
    SolidSphere, VisualKey, compile_scene_graph,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};

pub struct Conflict {
    pub kind: &'static str,
    pub path: String,
    pub other: String,
    pub center: Vec3,
    pub shapes: Vec<AreaBox>,
}

struct Part {
    owner: String,
    shape: AreaBox,
    permit: Option<String>,
}

pub struct Guide {
    path: String,
    pub role: LayoutRole,
    group: String,
    pub pose: GlobalTransform,
}

impl Guide {
    pub fn volume(&self) -> AreaBox {
        SolidBox {
            offset: Vec3::Y * 0.5,
            half_size: Vec3::splat(0.5),
        }
        .obstacle(self.pose)
    }
}

struct Link {
    source: String,
    key: String,
    position: Vec3,
}

#[derive(Default)]
pub struct Report {
    pub guides: Vec<Guide>,
    pub conflicts: Vec<Conflict>,
    parts: Vec<Part>,
    links: BTreeMap<String, Link>,
}

impl Report {
    pub fn inspect(lib: &Library, drag: Option<(&str, Placement)>) -> Result<Self> {
        Self::compose(lib, &lib.active, None, drag)
    }

    fn compose(
        lib: &Library,
        key: &str,
        candidate: Option<&SceneDocument>,
        drag: Option<(&str, Placement)>,
    ) -> Result<Self> {
        let lookup = |key: &str| {
            candidate
                .filter(|doc| doc.info().key == key)
                .or_else(|| lib.files.get(key).map(|file| &file.doc))
        };
        let root = lookup(key).ok_or_else(|| format!("Unknown layout root {key}"))?;
        let graph = compile_scene_graph(root, lookup)?;
        let nodes = root
            .compose_generated(lookup, &graph.results)
            .map_err(|e| e.to_string())?;
        let mut report = Self::default();
        let mut parents: HashMap<String, (GlobalTransform, Option<String>)> = HashMap::new();
        for node in nodes {
            let path = node.path;
            let parent = path.rsplit_once('/').map(|(p, _)| p);
            let (base, mut permit) =
                parent.map_or((GlobalTransform::IDENTITY, None), |p| parents[p].clone());
            let local = drag
                .filter(|(p, _)| *p == path)
                .map_or(node.placement, |(_, pose)| pose);
            let pose = base.mul_transform(local.transform());
            if let Some((source, entity)) = node.source {
                let e = lookup(&source).unwrap().world.entity(entity);
                let link = e.get::<SceneRef>();
                if let Some(link) = link {
                    report.links.insert(
                        path.clone(),
                        Link {
                            source,
                            key: link.key.clone(),
                            position: pose.translation(),
                        },
                    );
                }
                let mut shape = e
                    .get::<SolidBox>()
                    .map(|s| s.obstacle(pose))
                    .or_else(|| {
                        e.get::<SolidCapsule>()
                            .and_then(|s| s.obstacle(pose))
                            .map(|s| s.bounds_box())
                    })
                    .or_else(|| {
                        e.get::<SolidSphere>()
                            .and_then(|s| s.obstacle(pose))
                            .map(|s| s.bounds_box())
                    });
                if let Some(g) = e.get::<LayoutGuide>() {
                    let guide = Guide {
                        path: path.clone(),
                        pose,
                        group: g.group.clone(),
                        role: g.role,
                    };
                    match g.role {
                        LayoutRole::Permit | LayoutRole::Across | LayoutRole::Along => {
                            permit = Some(g.group.clone())
                        }
                        LayoutRole::Footprint => shape = Some(guide.volume()),
                        _ => {}
                    }
                    report.guides.push(guide);
                }
                if let Some(shape) = shape {
                    // Bare collider parts of one linked model can intentionally overlap.
                    let own =
                        link.is_some() || e.contains::<VisualKey>() || e.contains::<LayoutGuide>();
                    let owner = if own { &path } else { parent.unwrap_or(&path) };
                    report.parts.push(Part {
                        owner: owner.to_owned(),
                        shape,
                        permit: permit.clone(),
                    });
                }
            }
            parents.insert(path, (pose, permit));
        }
        report.check();
        Ok(report)
    }

    /// Compare the entire parent composition before committing a source edit.
    pub fn guard(lib: &Library, root: &str, candidate: &SceneDocument) -> Result<()> {
        let before = Self::compose(lib, root, None, None)?;
        if root != lib.active && !before.links.values().any(|link| link.key == lib.active) {
            return Err(format!("{} is not linked under {root}", lib.active));
        }
        let known: HashSet<_> = before
            .conflicts
            .iter()
            .map(|c| (c.kind, &c.path, &c.other))
            .collect();
        let mut after = Self::compose(lib, root, Some(candidate), None)?;
        after
            .conflicts
            .retain(|c| !known.contains(&(c.kind, &c.path, &c.other)));
        after.require_clear()
    }

    pub fn require_clear(&self) -> Result<()> {
        if let Some(first) = self.conflicts.first() {
            return Err(format!(
                "{} layout conflicts. First is {} at {} / {} near {}",
                self.conflicts.len(),
                first.kind,
                first.path,
                first.other,
                first.center
            ));
        }
        Ok(())
    }

    pub fn summary(&self, area: Option<(Vec3, f32)>) -> Value {
        let near = |pos: Vec3, extent: Vec3| {
            area.is_none_or(|(center, span)| {
                ((pos - center).abs() - extent).xz().max_element() <= span * 0.5
            })
        };
        let issues: Vec<_> = self.conflicts.iter().filter(|c| near(c.center, Vec3::ZERO)).map(|c|
            json!({"kind":c.kind,"path":c.path,"other":c.other,"center":c.center.to_array()})
        ).collect();
        let guides: Vec<_> = self.guides.iter().filter(|g| near(g.pose.translation(), g.volume().bounds())).map(|g|
            json!({"path":g.path,"role":format!("{:?}",g.role).to_lowercase(),"group":g.group,
                "world":g.pose.translation().to_array(),"axes":Mat3::from(g.pose.affine().matrix3).to_cols_array_2d()})
        ).collect();
        let mut result = json!({"guides":guides,"solid_parts":self.parts.len(),"total_issues":self.conflicts.len(),"issues":issues});
        if area.is_some() {
            result["nearby"] = Value::Array(self.links.iter().filter(|(_, link)| near(link.position, Vec3::ZERO))
                .map(|(path, link)| json!({"path":path,"source":link.source,"link":link.key,"world":link.position.to_array()})).collect());
            result["volumes"] = Value::Array(self.parts.iter().filter(|p| near(p.shape.center,p.shape.bounds()))
                .map(|p| json!({"owner":p.owner,"center":p.shape.center.to_array(),"half_axes":p.shape.half_axes.to_cols_array_2d()})).collect());
        }
        result
    }
}
