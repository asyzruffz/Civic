use super::{
    definition::*,
    loading::{Plan, SceneRequest},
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
}

/// Derived world pose. Authored Placement remains local to its document.
#[derive(Component, Debug, Copy, Clone)]
pub struct ScenePose(pub Placement);

pub(super) fn activate(world: &mut World, ticket: Entity, plan: Plan) {
    let registry = world.resource::<AppTypeRegistry>().clone();
    let mut created = Vec::new();
    let result = world.resource_scope(|world, assets: Mut<Assets<DynamicWorld>>| {
        instantiate(
            world,
            &assets,
            &registry.read(),
            ticket,
            &plan,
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
        world.entity_mut(ticket).remove::<SceneRequest>().insert((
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
            let pose = plan.pose.compose(*local);
            entity.insert((ScenePose(pose), Position(pose.position())));
            if let Some(shape) = entity.get::<SolidBox>().copied() {
                entity.insert(shape.obstacle(pose));
            }
        }
    }
    for (source, child) in &plan.children {
        let linked = map[source];
        instantiate(world, assets, registry, linked, child, created)?;
        world.entity_mut(linked).insert(SceneInstance {
            handle: child.handle.clone(),
        });
    }
    Ok(())
}
