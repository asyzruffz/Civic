use super::*;
use crate::{AreaBox, AreaCollider, AreaSphere, MovementPlugin, MovementSettings};
use avian3d::prelude::{RigidBody, SpatialQuery, SpatialQueryFilter};

fn hit(spatial: SpatialQuery) -> bool {
    spatial
        .cast_ray(Vec3::Y, Dir3::X, 10., true, &SpatialQueryFilter::default())
        .is_some()
}

#[test]
fn physics_runs_without_movement_and_tracks_collider_lifetimes() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(CivicPhysicsPlugin);
    assert!(!app.world().contains_resource::<MovementSettings>());
    let source = app
        .world_mut()
        .spawn(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(2., 1., 0.),
            Vec3::splat(0.5),
        )))
        .id();
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world_mut().run_system_cached(hit).unwrap());

    app.world_mut()
        .entity_mut(source)
        .insert(AreaCollider::Sphere(AreaSphere {
            center: Vec3::new(20., 1., 0.),
            radius: 1.,
        }));
    app.world_mut().run_schedule(FixedUpdate);
    assert!(!app.world_mut().run_system_cached(hit).unwrap());
    assert_eq!(
        app.world_mut()
            .query::<&RigidBody>()
            .iter(app.world())
            .count(),
        1
    );

    app.world_mut().entity_mut(source).remove::<AreaCollider>();
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(
        app.world_mut()
            .query::<&RigidBody>()
            .iter(app.world())
            .count(),
        0
    );
    assert!(app.world().get_entity(source).is_ok());

    app.world_mut()
        .entity_mut(source)
        .insert(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(2., 1., 0.),
            Vec3::splat(0.5),
        )));
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world_mut().run_system_cached(hit).unwrap());
    app.world_mut().entity_mut(source).despawn();
    app.world_mut().run_schedule(FixedUpdate);
    assert!(!app.world_mut().run_system_cached(hit).unwrap());
    assert_eq!(
        app.world_mut()
            .query::<&RigidBody>()
            .iter(app.world())
            .count(),
        0
    );
}

#[test]
fn movement_reuses_an_existing_physics_plugin() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins((CivicPhysicsPlugin, MovementPlugin));
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world().contains_resource::<MovementSettings>());
}
