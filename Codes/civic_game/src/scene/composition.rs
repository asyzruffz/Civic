//! Resolve an authoring snapshot without spawning gameplay entities.
use super::{
    SceneDocument,
    definition::*,
    loading::{Layout, MAX_DEPTH, MAX_ENTITIES},
};
use bevy::prelude::*;

pub struct SceneMember {
    pub source: String,
    pub entity: Entity,
    pub path: String,
    pub pose: GlobalTransform,
}

#[derive(Default)]
struct Composition {
    stack: Vec<String>,
    members: Vec<SceneMember>,
    layout: Layout,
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
        tree.layout.check(&mut World::new(), &self.info().key)?;
        Ok(tree.members)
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
                self.layout.solids.push((path.clone(), obstacle));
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
