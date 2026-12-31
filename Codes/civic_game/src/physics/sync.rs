//! Synchronize authored area shapes with Avian's spatial-query world.
use crate::AreaCollider;
use avian3d::prelude::{Collider, Position as PhysicsPosition, RigidBody, Rotation};
use bevy::{ecs::entity::EntityHashMap, prelude::*};

#[derive(Resource, Default)]
pub(super) struct AreaPhysics(EntityHashMap<Entity>);

pub(super) fn sync_colliders(
    mut commands: Commands,
    mut proxies: ResMut<AreaPhysics>,
    changed: Query<(Entity, &AreaCollider), Changed<AreaCollider>>,
    mut removed: RemovedComponents<AreaCollider>,
    existing: Query<(), With<AreaCollider>>,
) {
    for entity in removed.read() {
        if !existing.contains(entity)
            && let Some(proxy) = proxies.0.remove(&entity)
        {
            commands.entity(proxy).try_despawn();
        }
    }
    for (entity, shape) in &changed {
        if let Some(proxy) = proxies.0.remove(&entity) {
            commands.entity(proxy).try_despawn();
        }
        let (collider, center) = match *shape {
            AreaCollider::Box(shape) => {
                let Some(collider) = shape.collider() else {
                    error!(?entity, "invalid area collider convex hull");
                    continue;
                };
                (collider, shape.center)
            }
            AreaCollider::Capsule(shape) => (
                Collider::capsule_endpoints(shape.radius, shape.a, shape.b),
                Vec3::ZERO,
            ),
            AreaCollider::Sphere(shape) => (Collider::sphere(shape.radius), shape.center),
        };
        let proxy = commands
            .spawn((
                RigidBody::Static,
                PhysicsPosition(center),
                Rotation::IDENTITY,
                Transform::from_translation(center),
                GlobalTransform::from_translation(center),
                collider,
            ))
            .id();
        proxies.0.insert(entity, proxy);
    }
}
