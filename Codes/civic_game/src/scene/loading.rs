use super::{
    definition::*,
    instance::{self, SceneInstance, ScenePose},
    serialization::{Document, SceneSchema},
};
use crate::{AreaObstacle, AreaObstacles, Character, PlayableArea, Position};
use bevy::{asset::LoadState, prelude::*, world_serialization::DynamicWorld};
use std::collections::HashMap;

const MAX_DEPTH: usize = 32;
const MAX_ENTITIES: usize = 16_384;

/// Asset-root-relative paths. Only requests and live instances hold strong handles.
#[derive(Resource)]
pub struct SceneCatalog {
    paths: HashMap<String, String>,
}

impl Default for SceneCatalog {
    fn default() -> Self {
        Self {
            paths: HashMap::from([
                ("market.row".into(), "Scenes/Market/row.scn.ron".into()),
                ("market.stall".into(), "Scenes/Market/stall.scn.ron".into()),
            ]),
        }
    }
}

impl SceneCatalog {
    pub fn register(&mut self, key: &str, path: &str) -> Result<(), SceneError> {
        if !valid_key(key)
            || !path.ends_with(".scn.ron")
            || path.contains([':', '#', '\\'])
            || path.split('/').any(|s| matches!(s, "" | "." | ".."))
        {
            return Err(SceneError::new(
                key,
                format!("invalid scene key or path {path}"),
            ));
        }
        if self.paths.contains_key(key) {
            return Err(SceneError::new(key, "duplicate catalog key"));
        }
        self.paths.insert(key.to_owned(), path.to_owned());
        Ok(())
    }
}

/// Spawn on a fresh entity, optionally as a ChildOf a live instance or socket.
/// Despawn to cancel, or wait for SceneInstance or SceneError.
#[derive(Component)]
pub struct SceneRequest {
    key: String,
    pose: Placement,
    handles: HashMap<String, Handle<DynamicWorld>>,
}

impl SceneRequest {
    pub fn new(key: impl Into<String>, pose: Placement) -> Self {
        Self {
            key: key.into(),
            pose,
            handles: default(),
        }
    }
}

pub(super) struct Plan {
    pub handle: Handle<DynamicWorld>,
    pub pose: Placement,
    pub path: String,
    pub children: Vec<(Entity, Plan)>,
}

struct Resolver<'a> {
    catalog: &'a SceneCatalog,
    server: &'a AssetServer,
    assets: &'a Assets<DynamicWorld>,
    schema: &'a SceneSchema,
    handles: &'a mut HashMap<String, Handle<DynamicWorld>>,
    documents: &'a mut HashMap<String, Document>,
    stack: Vec<String>,
    remaining: usize,
    layout: Layout,
}

#[derive(Default)]
struct Layout {
    arrival: Option<(Vec2, Vec2)>,
    solids: Vec<(String, AreaObstacle)>,
}

impl Layout {
    fn check(&self, world: &mut World, path: &str) -> Result<(), SceneError> {
        let radius = world.get_resource::<PlayableArea>().map_or_else(
            || PlayableArea::default().clearance_radius,
            |area| area.clearance_radius,
        );
        let blocks = |obstacle: &AreaObstacle, point: Vec2| {
            (point - obstacle.center)
                .abs()
                .cmplt(obstacle.half_size + Vec2::splat(radius))
                .all()
        };
        if let Some((arrival, margin)) = self.arrival {
            if margin.min_element() < radius {
                return Err(SceneError::new(path, "PlayerSpawn outside district bounds"));
            }
            let mut live = world.query::<&AreaObstacle>();
            if live
                .iter(world)
                .chain(
                    world
                        .get_resource::<AreaObstacles>()
                        .into_iter()
                        .flat_map(|o| &o.0),
                )
                .any(|obstacle| blocks(obstacle, arrival))
            {
                return Err(SceneError::new(
                    path,
                    "PlayerSpawn overlaps existing geometry",
                ));
            }
        }
        let mut characters = world.query_filtered::<&Position, With<Character>>();
        for (id, obstacle) in &self.solids {
            if self.arrival.is_some_and(|(p, _)| blocks(obstacle, p))
                || characters.iter(world).any(|p| blocks(obstacle, p.0))
            {
                return Err(SceneError::new(
                    id,
                    "solid overlaps a character or PlayerSpawn",
                ));
            }
        }
        Ok(())
    }
}

impl Resolver<'_> {
    fn resolve(
        &mut self,
        key: &str,
        pose: Placement,
        path: &str,
    ) -> Result<Option<Plan>, SceneError> {
        if self.stack.iter().any(|ancestor| ancestor == key) {
            return Err(SceneError::new(path, format!("cycle through {key}")));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(SceneError::new(path, "nesting limit exceeded"));
        }
        if !pose.valid() {
            return Err(SceneError::new(path, "invalid pose"));
        }
        let source = self
            .catalog
            .paths
            .get(key)
            .ok_or_else(|| SceneError::new(path, format!("unknown scene {key}")))?;
        let handle = self
            .handles
            .entry(key.to_owned())
            .or_insert_with(|| self.server.load(source.clone()))
            .clone();
        let Some(scene) = self.assets.get(&handle) else {
            if let LoadState::Failed(error) = self.server.load_state(handle.id()) {
                return Err(SceneError::new(path, format!("{source}: {error}")));
            }
            return Ok(None);
        };
        self.remaining = self
            .remaining
            .checked_sub(scene.entities.len())
            .ok_or_else(|| SceneError::new(path, "expanded entity limit exceeded"))?;
        if !self.documents.contains_key(key) {
            let doc = self.schema.inspect(scene, &format!("{path} ({source})"))?;
            if doc.info.key != key {
                return Err(SceneError::new(
                    path,
                    format!("{source} declares {} instead of {key}", doc.info.key),
                ));
            }
            self.documents.insert(key.to_owned(), doc);
        }
        let doc = &self.documents[key];
        if !self.stack.is_empty() && !matches!(doc.info.kind, SceneKind::Micro) {
            return Err(SceneError::new(
                path,
                "a nested scene must be a micro scene",
            ));
        }
        let mut links = Vec::new();
        for item in &doc.items {
            let composed = pose.compose(item.placement);
            if !composed.valid() {
                return Err(SceneError::new(
                    format!("{path}/{}", item.id),
                    "non-finite world coordinates",
                ));
            }
            if item.arrival
                && let SceneKind::District { half_size } = doc.info.kind
            {
                self.layout.arrival = Some((
                    composed.position(),
                    half_size - item.placement.position().abs(),
                ));
            }
            if let Some(shape) = item.solid {
                let obstacle = shape.obstacle(composed);
                let id = format!("{path}/{}", item.id);
                if !(obstacle.center.abs() + obstacle.half_size).is_finite() {
                    return Err(SceneError::new(id, "invalid world-space solid"));
                }
                self.layout.solids.push((id, obstacle));
            }
            if let Some(child) = &item.reference {
                links.push((
                    item.file_id,
                    child.clone(),
                    composed,
                    format!("{path}/{}", item.id),
                ));
            }
        }

        // Follow all siblings in one pass, even when an earlier child is loading.
        self.stack.push(key.to_owned());
        let mut children = Vec::new();
        let mut ready = true;
        for (file_id, child, child_pose, child_path) in links {
            match self.resolve(&child, child_pose, &child_path)? {
                Some(plan) => children.push((file_id, plan)),
                None => ready = false,
            }
        }
        self.stack.pop();
        Ok(ready.then(|| Plan {
            handle,
            pose,
            path: path.to_owned(),
            children,
        }))
    }
}

fn placement(
    world: &World,
    ticket: Entity,
    request: &SceneRequest,
) -> Result<Placement, SceneError> {
    let Some(parent) = world.get::<ChildOf>(ticket).map(ChildOf::parent) else {
        return Ok(request.pose);
    };
    let Some(pose) = world.get::<ScenePose>(parent) else {
        return Err(SceneError::new(
            &request.key,
            "parent has no active scene pose",
        ));
    };
    if !request.pose.valid() {
        return Err(SceneError::new(&request.key, "invalid pose"));
    }
    if world.get::<Socket>(parent).is_some()
        && world.get::<Children>(parent).is_some_and(|children| {
            children
                .iter()
                .any(|child| world.get::<SceneInstance>(child).is_some())
        })
    {
        return Err(SceneError::new(&request.key, "socket is already occupied"));
    }
    Ok(pose.0.compose(request.pose))
}

// Validate and write under one exclusive borrow. A hot reload or a second
// request cannot change the asset or occupy the same socket between the two.
pub(super) fn advance(world: &mut World, tickets: &mut QueryState<Entity, With<SceneRequest>>) {
    let mut documents = HashMap::new();
    let pending: Vec<_> = tickets.iter(world).collect();
    for ticket in pending {
        let Some(mut request) = world.get_mut::<SceneRequest>(ticket) else {
            continue;
        };
        let mut handles = std::mem::take(&mut request.handles);
        let request = world.get::<SceneRequest>(ticket).unwrap();
        let mut resolver = Resolver {
            catalog: world.resource(),
            server: world.resource(),
            assets: world.resource(),
            schema: world.resource(),
            handles: &mut handles,
            documents: &mut documents,
            stack: Vec::new(),
            remaining: MAX_ENTITIES,
            layout: default(),
        };
        let result = placement(world, ticket, request)
            .and_then(|pose| resolver.resolve(&request.key, pose, &request.key));
        let layout = resolver.layout;
        let result = result.and_then(|plan| {
            if let Some(plan) = &plan {
                if world.get::<ChildOf>(ticket).is_some() && layout.arrival.is_some() {
                    return Err(SceneError::new(
                        &plan.path,
                        "only micro scenes can be attached",
                    ));
                }
                layout.check(world, &plan.path)?;
            }
            Ok(plan)
        });
        match result {
            Ok(None) => world.get_mut::<SceneRequest>(ticket).unwrap().handles = handles,
            Err(error) => {
                world
                    .entity_mut(ticket)
                    .remove::<SceneRequest>()
                    .insert(error);
            }
            Ok(Some(plan)) => instance::activate(world, ticket, plan),
        }
    }
}
