use super::{
    definition::*,
    loading::{Plan, SceneInstanceMode, SceneRequest},
    serialization::FileEntity,
};
use crate::Position;
use bevy::{ecs::entity::EntityHashMap, prelude::*, world_serialization::DynamicWorld};

/// The ticket becomes the root. A linked placement is itself the root of its child scene.
#[derive(Component)]
pub struct SceneInstance {
    pub handle: Handle<DynamicWorld>,
}

impl SceneInstance {
    /// Resolve a local path relative to this instance, e.g. "west-01/counter".
    pub fn find(world: &World, root: Entity, path: &str) -> Option<Entity> {
        path.split('/').try_fold(root, |parent, segment| {
            world.get::<SceneInstance>(parent)?;
            world.get::<Children>(parent)?.iter().find(|&child| {
                world
                    .get::<LocalId>(child)
                    .is_some_and(|id| id.0 == segment)
            })
        })
    }

    /// Stable generated choices within an instance, including nested scenes.
    pub fn generated(world: &World, root: Entity) -> Vec<(String, String, Placement)> {
        fn visit(
            world: &World,
            root: Entity,
            prefix: &str,
            output: &mut Vec<(String, String, Placement)>,
        ) {
            if let Some(children) = world.get::<Children>(root) {
                for child in children.iter() {
                    let Some(id) = world.get::<LocalId>(child) else {
                        continue;
                    };
                    let path = if prefix.is_empty() {
                        id.0.clone()
                    } else {
                        format!("{prefix}/{}", id.0)
                    };
                    if world.get::<GeneratedSceneInstance>(child).is_some()
                        && let (Some(reference), Some(placement)) =
                            (world.get::<SceneRef>(child), world.get::<Placement>(child))
                    {
                        output.push((path.clone(), reference.key.clone(), *placement));
                    }
                    if world.get::<SceneInstance>(child).is_some() {
                        visit(world, child, &path, output);
                    }
                }
            }
        }
        let mut result = Vec::new();
        visit(world, root, "", &mut result);
        result.sort_by(|a, b| a.0.cmp(&b.0));
        result
    }
}

/// Derived world pose. Authored Placement remains local to its document.
#[derive(Component, Debug, Copy, Clone)]
pub struct ScenePose(pub GlobalTransform);

/// Marks a presentation-mode scene entity for client adapters.
#[derive(Component)]
pub struct ClientSceneEntity;

/// A runtime-generated link is rebuilt from its recipe, not saved as authored content.
#[derive(Component)]
pub(super) struct GeneratedSceneInstance;

pub(super) fn activate(world: &mut World, ticket: Entity, plan: Plan) {
    let registry = world.resource::<AppTypeRegistry>().clone();
    let mode = world.get::<SceneRequest>(ticket).unwrap().mode;
    let mut created = Vec::new();
    let result = world.resource_scope(|world, assets: Mut<Assets<DynamicWorld>>| {
        instantiate(
            world,
            &assets,
            &registry.read(),
            ticket,
            &plan,
            mode,
            &mut created,
        )
    });
    if let Err(error) = result {
        // Reflected writes can fail after allocating only part of a document.
        for entity in created {
            if let Ok(entity) = world.get_entity_mut(entity) {
                entity.despawn();
            }
        }
        world
            .entity_mut(ticket)
            .remove::<SceneRequest>()
            .insert(error);
    } else {
        let local = world.get::<SceneRequest>(ticket).unwrap().pose.transform();
        if mode == SceneInstanceMode::Client {
            world.entity_mut(ticket).insert(ClientSceneEntity);
        }
        world.entity_mut(ticket).remove::<SceneRequest>().insert((
            local,
            plan.pose,
            SceneInstance {
                handle: plan.handle,
            },
            ScenePose(plan.pose),
        ));
    }
}

fn instantiate(
    world: &mut World,
    assets: &Assets<DynamicWorld>,
    registry: &bevy::reflect::TypeRegistry,
    root: Entity,
    plan: &Plan,
    mode: SceneInstanceMode,
    created: &mut Vec<Entity>,
) -> Result<(), SceneError> {
    let scene = assets
        .get(&plan.handle)
        .ok_or_else(|| SceneError::new(&plan.path, "scene unloaded during activation"))?;
    let mut map = EntityHashMap::default();
    let result = scene.write_to_world_with(world, &mut map, registry);
    created.extend(map.values().copied());
    result.map_err(|e| SceneError::new(&plan.path, e.to_string()))?;

    for source in &scene.entities {
        let mut entity = world.entity_mut(map[&source.entity]);
        entity.insert((ChildOf(root), FileEntity(source.entity)));
        if let Some(local) = entity.get::<Placement>() {
            let local = local.transform();
            let pose = plan.pose.mul_transform(local);
            entity.insert((local, pose, ScenePose(pose), Position(pose.translation())));
            if mode == SceneInstanceMode::Client {
                entity.insert(ClientSceneEntity);
            }
            if mode == SceneInstanceMode::Server
                && let Some(d) = entity.get::<SceneDialogue>().cloned()
            {
                entity.insert(crate::Interactable {
                    range: d.range,
                    interaction: crate::Interaction::Dialogue {
                        speaker: d.speaker,
                        messages: d.messages,
                    },
                });
            }
            if mode == SceneInstanceMode::Server
                && let Some(t) = entity.get::<SceneLanding>().copied()
            {
                entity.insert(crate::WorldLanding {
                    landing: crate::RaisedLanding {
                        half_width: t.half_width,
                        back_z: t.back_z,
                        platform_front_z: t.platform_front_z,
                        ramp_end_z: t.ramp_end_z,
                        height: t.height,
                    },
                    pose,
                });
            }
            if mode == SceneInstanceMode::Server
                && let Some(shape) = entity.get::<SolidBox>().copied()
            {
                entity.insert(shape.obstacle(pose));
            }
        }
    }
    for (source, child) in &plan.children {
        let linked = map[source];
        instantiate(world, assets, registry, linked, child, mode, created)?;
        world.entity_mut(linked).insert(SceneInstance {
            handle: child.handle.clone(),
        });
    }
    for (item, child) in &plan.generated {
        let local = item.placement.transform();
        let mut entity = world.spawn((
            LocalId(format!("generated-{}", item.pitch)),
            item.placement,
            SceneRef {
                key: item.key.clone(),
            },
            GeneratedSceneInstance,
            local,
            child.pose,
            ScenePose(child.pose),
            Position(child.pose.translation()),
            ChildOf(root),
        ));
        if mode == SceneInstanceMode::Client {
            entity.insert(ClientSceneEntity);
        }
        let linked = entity.id();
        created.push(linked);
        instantiate(world, assets, registry, linked, child, mode, created)?;
        world.entity_mut(linked).insert(SceneInstance {
            handle: child.handle.clone(),
        });
    }
    Ok(())
}

/// Choose the first clear spawn in stable local-ID order when starting a session.
/// Bounds on the root document, when present, constrain the whole character.
pub fn select_scene_spawn(
    world: &mut World,
    root: Entity,
    radius: f32,
) -> Result<Entity, SceneError> {
    if !radius.is_finite() || radius <= 0. {
        return Err(SceneError::new("session", "invalid character radius"));
    }
    let mut entities = vec![root];
    let mut i = 0;
    while i < entities.len() {
        if let Some(children) = world.get::<Children>(entities[i]) {
            entities.extend(children.iter());
        }
        i += 1;
    }
    let bounds = world
        .get::<Children>(root)
        .into_iter()
        .flatten()
        .find_map(|id| world.get::<SceneInfo>(*id).and_then(|info| info.bounds));
    let root_pose = world
        .get::<ScenePose>(root)
        .map_or(GlobalTransform::IDENTITY, |v| v.0);
    let mut spawns = entities
        .iter()
        .copied()
        .filter(|id| world.get::<PlayerSpawn>(*id).is_some())
        .collect::<Vec<_>>();
    spawns.sort_by_key(|id| {
        world
            .get::<LocalId>(*id)
            .map(|x| x.0.clone())
            .unwrap_or_default()
    });
    let mut obstacle_query = world.query::<&crate::AreaObstacle>();
    let solids = obstacle_query
        .iter(world)
        .copied()
        .chain(
            world
                .get_resource::<crate::AreaObstacles>()
                .into_iter()
                .flat_map(|v| v.0.iter().copied()),
        )
        .collect::<Vec<_>>();
    let mut characters = world.query_filtered::<&crate::Position, With<crate::Character>>();
    let occupied = characters.iter(world).map(|v| v.0).collect::<Vec<_>>();
    for id in spawns {
        let Some(pose) = world.get::<ScenePose>(id) else {
            continue;
        };
        let p = pose.0.translation();
        let body = Vec3::new(radius, crate::movement::BODY_HEIGHT * 0.5, radius);
        if let Some(half) = bounds {
            let inv = root_pose.affine().inverse();
            if (inv.transform_point3(p + Vec3::Y * body.y).abs()
                + Mat3::from(inv.matrix3).abs() * body)
                .cmpgt(half)
                .any()
            {
                continue;
            }
        }
        if solids.iter().any(|obstacle| obstacle.blocks(p, radius))
            || occupied.iter().any(|other| {
                let d = (p - *other).abs();
                d.x < radius * 2. && d.z < radius * 2. && d.y < crate::movement::BODY_HEIGHT
            })
        {
            continue;
        }
        return Ok(id);
    }
    Err(SceneError::new("session", "no suitable player spawn"))
}
