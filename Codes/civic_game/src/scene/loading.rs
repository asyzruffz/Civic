use super::{
    definition::*,
    instance::{self, SceneInstance, ScenePose},
    serialization::{Document, SceneSchema},
};
use crate::AreaObstacle;
use bevy::{asset::LoadState, prelude::*, world_serialization::DynamicWorld};
use std::collections::HashMap;

pub(super) const MAX_DEPTH: usize = 32;
pub(super) const MAX_ENTITIES: usize = 16_384;

/// Asset-root-relative paths. Only requests and live instances hold strong handles.
#[derive(Resource)]
pub struct SceneCatalog {
    pub(super) paths: HashMap<String, String>,
}

impl Default for SceneCatalog {
    fn default() -> Self {
        let mut paths = HashMap::from([
            ("market.root".into(), "Scenes/Market/root.scn.ron".into()),
            ("market.row".into(), "Scenes/Market/row.scn.ron".into()),
            ("market.stall".into(), "Scenes/Market/stall.scn.ron".into()),
        ]);
        for group in [
            "ground",
            "landing",
            "vehicles",
            "stalls",
            "shops",
            "shop-entrances",
            "trees",
            "lamps",
            "benches",
            "sign",
            "interactions",
            "spawns",
        ] {
            paths.insert(
                format!("market.group.{group}"),
                format!("Scenes/Market/Groups/{group}.scn.ron"),
            );
        }
        for id in [
            "market-grass",
            "market-roads",
            "market-sidewalks",
            "market-paving",
            "market-markings",
            "market-boundaries",
            "shop-entrance",
            "performance-landing",
            "player-spawn",
            "mara",
            "alex",
            "notice-board",
            "market-display",
            "southwest-sedan",
            "southeast-van",
            "east-sedan",
            "west-van",
            "northwest-stall",
            "southwest-stall",
            "northeast-stall",
            "southeast-stall",
            "west-landing-rail",
            "east-landing-rail",
            "back-landing-rail",
            "northwest-shop",
            "southwest-shop",
            "north-center-shop",
            "south-center-shop",
            "northeast-shop",
            "southeast-shop",
            "west-north-shop",
            "west-center-shop",
            "west-south-shop",
            "east-north-shop",
            "east-center-shop",
            "east-south-shop",
            "northwest-tree",
            "northeast-tree",
            "southwest-tree",
            "southeast-tree",
            "west-lamp",
            "east-lamp",
            "west-bench",
            "east-bench",
            "market-sign",
        ] {
            paths.insert(
                format!("market.object.{id}"),
                format!("Scenes/Market/Parts/{id}.scn.ron"),
            );
        }
        Self { paths }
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SceneInstanceMode {
    Client,
    Server,
}

/// Spawn on a fresh entity, optionally as a ChildOf a live instance or socket.
/// Despawn to cancel, or wait for SceneInstance or SceneError.
#[derive(Component)]
pub struct SceneRequest {
    key: String,
    pub(super) pose: Placement,
    pub(super) mode: SceneInstanceMode,
    handles: HashMap<String, Handle<DynamicWorld>>,
    clearance: Option<Option<Entity>>,
    seed: Option<u64>,
}

impl SceneRequest {
    pub fn new(key: impl Into<String>, pose: Placement) -> Self {
        Self::with_mode(key, pose, SceneInstanceMode::Server)
    }

    pub fn with_mode(key: impl Into<String>, pose: Placement, mode: SceneInstanceMode) -> Self {
        Self {
            key: key.into(),
            pose,
            mode,
            handles: default(),
            clearance: None,
            seed: None,
        }
    }

    /// Load the authored hierarchy for presentation without creating gameplay state.
    pub fn for_client(key: impl Into<String>, pose: Placement) -> Self {
        Self::with_mode(key, pose, SceneInstanceMode::Client)
    }

    /// Recheck existing scene geometry and characters immediately before activation.
    /// A replacement can disregard the instance it will atomically replace.
    pub fn with_clearance(mut self, replacing: Option<Entity>) -> Self {
        self.clearance = Some(replacing);
        self
    }

    /// Override the root scene recipe's authored seed for this instance.
    pub fn with_seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }
}

pub(super) struct Plan {
    pub handle: Handle<DynamicWorld>,
    pub pose: GlobalTransform,
    pub path: String,
    pub children: Vec<(Entity, Plan)>,
    pub generated: Vec<(super::GeneratedScene, Plan)>,
}

struct Resolver<'a> {
    catalog: &'a SceneCatalog,
    server: &'a AssetServer,
    assets: &'a Assets<DynamicWorld>,
    schema: &'a SceneSchema,
    generated: &'a super::SceneGenerated,
    content: &'a super::SceneContent,
    seed: Option<u64>,
    handles: &'a mut HashMap<String, Handle<DynamicWorld>>,
    documents: &'a mut HashMap<String, Document>,
    stack: Vec<String>,
    remaining: usize,
    layout: Layout,
}

#[derive(Default)]
pub(super) struct Layout {
    pub(super) solids: Vec<(String, AreaObstacle)>,
}

impl Layout {
    pub(super) fn check(&self, _world: &mut World, _path: &str) -> Result<(), SceneError> {
        Ok(())
    }

    fn check_clearance(
        &self,
        world: &mut World,
        replacing: Option<Entity>,
    ) -> Result<(), SceneError> {
        let mut query = world.query::<(Entity, &AreaObstacle)>();
        let belongs_to_replacement = |mut entity: Entity| {
            while let Ok(current) = world.get_entity(entity) {
                if Some(entity) == replacing {
                    return true;
                }
                let Some(parent) = current.get::<ChildOf>() else {
                    break;
                };
                entity = parent.parent();
            }
            false
        };
        let solids: Vec<_> = query
            .iter(world)
            .filter(|(entity, _)| !belongs_to_replacement(*entity))
            .map(|(_, solid)| *solid)
            .chain(
                world
                    .get_resource::<crate::AreaObstacles>()
                    .into_iter()
                    .flat_map(|v| v.0.iter().copied()),
            )
            .collect();
        let mut query = world.query_filtered::<&crate::Position, With<crate::Character>>();
        let characters: Vec<_> = query.iter(world).map(|p| p.0).collect();
        let radius = world
            .get_resource::<crate::PlayableArea>()
            .map_or(0.85, |a| a.clearance_radius);
        for (path, solid) in &self.solids {
            if solids.iter().any(|other| {
                (solid.center - other.center)
                    .abs()
                    .cmplt(solid.bounds() + other.bounds())
                    .all()
            }) || characters.iter().any(|feet| solid.blocks(*feet, radius))
            {
                return Err(SceneError::new(path, "placement is obstructed"));
            }
        }
        Ok(())
    }
}

impl Resolver<'_> {
    fn resolve(
        &mut self,
        key: &str,
        pose: GlobalTransform,
        path: &str,
    ) -> Result<Option<Plan>, SceneError> {
        if self.stack.iter().any(|ancestor| ancestor == key) {
            return Err(SceneError::new(path, format!("cycle through {key}")));
        }
        if self.stack.len() >= MAX_DEPTH {
            return Err(SceneError::new(path, "nesting limit exceeded"));
        }
        if !valid_pose(pose) {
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
        let generated = if doc.generator {
            match (self.content, self.seed.filter(|_| self.stack.is_empty())) {
                (super::SceneContent::Loading, _) => return Ok(None),
                (super::SceneContent::Failed(error), _) => {
                    return Err(SceneError::new(path, error.clone()));
                }
                (super::SceneContent::Ready(_), Some(seed)) => {
                    let mut recipe = self
                        .generated
                        .1
                        .get(key)
                        .ok_or_else(|| SceneError::new(path, "missing generator recipe"))?
                        .clone();
                    recipe.seed = seed;
                    super::generate_scenes(&recipe)?.placements
                }
                (super::SceneContent::Ready(_), None) => self
                    .generated
                    .0
                    .get(key)
                    .ok_or_else(|| SceneError::new(path, "missing resolved generator"))?
                    .placements
                    .clone(),
            }
        } else {
            Vec::new()
        };

        let mut links = Vec::new();
        for item in &doc.items {
            let composed = pose.mul_transform(item.placement.transform());
            if !valid_pose(composed) {
                return Err(SceneError::new(
                    format!("{path}/{}", item.id),
                    "non-finite world coordinates",
                ));
            }

            if let Some(shape) = item.solid {
                let obstacle = shape.obstacle(composed);
                let id = format!("{path}/{}", item.id);
                if !(obstacle.center.abs() + obstacle.bounds()).is_finite() {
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
        let mut generated_children = Vec::new();
        for item in generated {
            self.remaining = self
                .remaining
                .checked_sub(1)
                .ok_or_else(|| SceneError::new(path, "expanded entity limit exceeded"))?;
            let child_pose = pose.mul_transform(item.placement.transform());
            let child_path = format!("{path}/generated-{}", item.pitch);
            match self.resolve(&item.key, child_pose, &child_path)? {
                Some(plan) => generated_children.push((item, plan)),
                None => ready = false,
            }
        }
        self.stack.pop();
        Ok(ready.then(|| Plan {
            handle,
            pose,
            path: path.to_owned(),
            children,
            generated: generated_children,
        }))
    }
}

fn placement(
    world: &World,
    ticket: Entity,
    request: &SceneRequest,
) -> Result<GlobalTransform, SceneError> {
    if !request.pose.valid() {
        return Err(SceneError::new(&request.key, "invalid pose"));
    }
    let Some(parent) = world.get::<ChildOf>(ticket).map(ChildOf::parent) else {
        return Ok(GlobalTransform::from(request.pose.transform()));
    };
    let Some(pose) = world.get::<ScenePose>(parent) else {
        return Err(SceneError::new(
            &request.key,
            "parent has no active scene pose",
        ));
    };
    if world.get::<Socket>(parent).is_some()
        && world.get::<Children>(parent).is_some_and(|children| {
            children
                .iter()
                .any(|child| world.get::<SceneInstance>(child).is_some())
        })
    {
        return Err(SceneError::new(&request.key, "socket is already occupied"));
    }
    Ok(pose.0.mul_transform(request.pose.transform()))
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
            generated: world.resource(),
            content: world.resource(),
            seed: request.seed,
            handles: &mut handles,
            documents: &mut documents,
            stack: Vec::new(),
            remaining: MAX_ENTITIES,
            layout: default(),
        };
        let result = placement(world, ticket, request)
            .and_then(|pose| resolver.resolve(&request.key, pose, &request.key));
        let layout = resolver.layout;
        let clearance = request.clearance;
        let result = result.and_then(|plan| {
            if let Some(plan) = &plan {
                layout.check(world, &plan.path)?;
                if let Some(replacing) = clearance {
                    layout.check_clearance(world, replacing)?;
                }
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
