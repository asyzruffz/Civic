//! Resolve an authoring snapshot without spawning gameplay entities.
use super::{
    GenerationResult, SceneDocument,
    definition::*,
    loading::{MAX_DEPTH, MAX_ENTITIES},
};
use bevy::prelude::*;
use std::collections::BTreeMap;

pub struct SceneMember {
    pub source: String,
    pub entity: Entity,
    pub path: String,
    pub pose: GlobalTransform,
}

/// A local transform in a generated preview. Synthetic links have no source entity.
pub struct GeneratedPreviewNode {
    pub path: String,
    pub source: Option<(String, Entity)>,
    pub placement: Placement,
}

#[derive(Default)]
struct Composition {
    stack: Vec<String>,
    members: Vec<SceneMember>,
    count: usize,
}

impl SceneDocument {
    /// Expand linked documents in depth-first order. Entity IDs refer to each source world.
    pub fn compose<'a>(
        &self,
        lookup: impl Fn(&str) -> Option<&'a SceneDocument>,
    ) -> Result<Vec<SceneMember>, SceneError> {
        let mut tree = Composition::default();
        tree.visit(self, GlobalTransform::IDENTITY, "", &lookup)?;
        Ok(tree.members)
    }

    /// Expand authored and generated links in the same hierarchy as runtime instantiation.
    pub fn compose_generated<'a>(
        &self,
        lookup: impl Fn(&str) -> Option<&'a SceneDocument>,
        generated: &BTreeMap<String, GenerationResult>,
    ) -> Result<Vec<GeneratedPreviewNode>, SceneError> {
        fn visit<'a>(
            doc: &SceneDocument,
            lookup: &impl Fn(&str) -> Option<&'a SceneDocument>,
            generated: &BTreeMap<String, GenerationResult>,
            prefix: &str,
            pose: GlobalTransform,
            stack: &mut Vec<String>,
            nodes: &mut Vec<GeneratedPreviewNode>,
        ) -> Result<(), SceneError> {
            let key = &doc.info().key;
            if stack.contains(key) {
                return Err(SceneError::new(prefix, format!("cycle through {key}")));
            }
            if stack.len() >= MAX_DEPTH {
                return Err(SceneError::new(prefix, "scene exceeds expansion limits"));
            }
            stack.push(key.clone());
            for &entity in &doc.entities {
                if nodes.len() >= MAX_ENTITIES {
                    return Err(SceneError::new(prefix, "scene exceeds expansion limits"));
                }
                let item = doc
                    .world
                    .get_entity(entity)
                    .map_err(|error| SceneError::new(prefix, error.to_string()))?;
                let id = item
                    .get::<LocalId>()
                    .ok_or_else(|| SceneError::new(prefix, "missing LocalId"))?;
                let placement = *item
                    .get::<Placement>()
                    .ok_or_else(|| SceneError::new(prefix, "missing Placement"))?;
                let path = format!("{prefix}{}", id.0);
                let composed = pose.mul_transform(placement.transform());
                if !placement.valid() || !valid_pose(composed) {
                    return Err(SceneError::new(&path, "invalid placement"));
                }
                nodes.push(GeneratedPreviewNode {
                    path: path.clone(),
                    source: Some((key.clone(), entity)),
                    placement,
                });
                if let Some(link) = item.get::<SceneRef>() {
                    let child = lookup(&link.key)
                        .filter(|doc| doc.info().key == link.key)
                        .ok_or_else(|| {
                            SceneError::new(&path, format!("unknown scene {}", link.key))
                        })?;
                    visit(
                        child,
                        lookup,
                        generated,
                        &format!("{path}/"),
                        composed,
                        stack,
                        nodes,
                    )?;
                }
            }
            if let Some(result) = generated.get(key) {
                for item in &result.placements {
                    if nodes.len() >= MAX_ENTITIES {
                        return Err(SceneError::new(prefix, "scene exceeds expansion limits"));
                    }
                    let path = format!("{prefix}generated-{}", item.pitch);
                    let composed = pose.mul_transform(item.placement.transform());
                    if !valid_pose(composed) {
                        return Err(SceneError::new(&path, "invalid placement"));
                    }
                    nodes.push(GeneratedPreviewNode {
                        path: path.clone(),
                        source: None,
                        placement: item.placement,
                    });
                    let child = lookup(&item.key)
                        .filter(|doc| doc.info().key == item.key)
                        .ok_or_else(|| {
                            SceneError::new(&path, format!("unknown scene {}", item.key))
                        })?;
                    visit(
                        child,
                        lookup,
                        generated,
                        &format!("{path}/"),
                        composed,
                        stack,
                        nodes,
                    )?;
                }
            }
            stack.pop();
            Ok(())
        }
        let mut nodes = Vec::new();
        visit(
            self,
            &lookup,
            generated,
            "",
            GlobalTransform::IDENTITY,
            &mut Vec::new(),
            &mut nodes,
        )?;
        Ok(nodes)
    }
}

impl Composition {
    fn visit<'a>(
        &mut self,
        doc: &SceneDocument,
        parent: GlobalTransform,
        prefix: &str,
        lookup: &impl Fn(&str) -> Option<&'a SceneDocument>,
    ) -> Result<(), SceneError> {
        let info = doc.info();
        if self.stack.contains(&info.key) {
            return Err(SceneError::new(
                prefix,
                format!("cycle through {}", info.key),
            ));
        }
        self.count += doc.entities.len() + 1;
        if self.stack.len() >= MAX_DEPTH || self.count > MAX_ENTITIES {
            return Err(SceneError::new(prefix, "scene exceeds expansion limits"));
        }

        self.stack.push(info.key.clone());
        for &entity in &doc.entities {
            let item = doc
                .world
                .get_entity(entity)
                .map_err(|e| SceneError::new(prefix, e.to_string()))?;
            let id = item
                .get::<LocalId>()
                .ok_or_else(|| SceneError::new(prefix, "missing LocalId"))?;
            let path = format!("{prefix}{}", id.0);
            let local = item
                .get::<Placement>()
                .ok_or_else(|| SceneError::new(&path, "missing Placement"))?;
            let pose = parent.mul_transform(local.transform());
            if !local.valid() || !valid_pose(pose) {
                return Err(SceneError::new(&path, "invalid placement"));
            }
            if let Some(shape) = item.get::<SolidBox>() {
                let obstacle = shape.obstacle(pose);
                if !(obstacle.center.abs() + obstacle.bounds()).is_finite() {
                    return Err(SceneError::new(&path, "invalid world-space solid"));
                }
            }
            if let Some(shape) = item.get::<SolidCapsule>() {
                shape.obstacle(pose).ok_or_else(|| {
                    SceneError::new(
                        &path,
                        "capsule requires a finite uniformly scaled transform",
                    )
                })?;
            }
            if let Some(shape) = item.get::<SolidSphere>() {
                shape.obstacle(pose).ok_or_else(|| {
                    SceneError::new(&path, "sphere requires a finite uniformly scaled transform")
                })?;
            }

            self.members.push(SceneMember {
                source: info.key.clone(),
                entity,
                path: path.clone(),
                pose,
            });
            if let Some(link) = item.get::<SceneRef>() {
                let child = lookup(&link.key)
                    .filter(|s| s.info().key == link.key)
                    .ok_or_else(|| SceneError::new(&path, format!("unknown scene {}", link.key)))?;
                self.visit(child, pose, &format!("{path}/"), lookup)?;
            }
        }
        self.stack.pop();
        Ok(())
    }
}
