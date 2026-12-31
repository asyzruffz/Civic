use super::*;
use crate::physics::BODY_HEIGHT;
use crate::{
    AreaBox, AreaCapsule, AreaCollider, AreaSphere, Character, Facing, Position, RaisedLanding,
    WorldLanding,
};
use bevy::prelude::*;
use std::{f32::consts::FRAC_PI_4, time::Duration};

fn move_with_shapes<'a>(
    position: Vec3,
    delta: Vec3,
    radius: f32,
    colliders: impl IntoIterator<Item = &'a AreaCollider>,
) -> Vec3 {
    fn apply(
        In((position, delta, radius)): In<(Vec3, Vec3, f32)>,
        controller: avian3d::prelude::MoveAndSlide,
    ) -> Vec3 {
        super::move_with_shapes(&controller, position, delta, radius)
    }
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    for collider in colliders {
        app.world_mut().spawn(*collider);
    }
    app.world_mut().run_schedule(FixedUpdate);
    app.world_mut()
        .run_system_cached_with(apply, (position, delta, radius))
        .unwrap()
}

#[test]
fn capsule_collision_has_rounded_corners_and_stops_swept_motion() {
    let capsule = AreaCapsule {
        a: Vec3::Y,
        b: Vec3::Y * 2.,
        radius: 1.,
    };
    assert!(capsule.blocks(Vec3::new(0.5, 0., 0.5), 0.1));
    assert!(!capsule.blocks(Vec3::new(0.95, 0., 0.95), 0.01));
    assert!(capsule.separates(Vec3::new(-3., 0., 0.), Vec3::new(3., 0., 0.)));
    assert!(!capsule.separates(Vec3::new(-3., 0., 3.), Vec3::new(3., 0., 3.)));
    let collider = AreaCollider::Capsule(capsule);
    let result = move_with_shapes(Vec3::new(-4., 0., 0.), Vec3::X * 8., 0.2, [&collider]);
    assert!(result.x < -1.19 && result.x > -1.3, "{result:?}");
}

#[test]
fn sphere_collision_uses_round_volume_and_sweeps() {
    let sphere = AreaSphere {
        center: Vec3::Y,
        radius: 1.,
    };
    assert!(sphere.blocks(Vec3::new(0.5, 0., 0.5), 0.1));
    assert!(!sphere.blocks(Vec3::new(0.95, 0., 0.95), 0.01));
    let collider = AreaCollider::Sphere(sphere);
    let result = move_with_shapes(Vec3::new(-4., 0., 0.), Vec3::X * 8., 0.2, [&collider]);
    assert!(result.x < -1.19 && result.x > -1.3, "{result:?}");
}

#[test]
fn movement_queries_every_area_collider_shape() {
    let shapes = [
        AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(2., 1., 0.),
            Vec3::splat(0.5),
        )),
        AreaCollider::Capsule(AreaCapsule {
            a: Vec3::new(2., 0.5, 0.),
            b: Vec3::new(2., 1.5, 0.),
            radius: 0.5,
        }),
        AreaCollider::Sphere(AreaSphere {
            center: Vec3::new(2., 1., 0.),
            radius: 0.5,
        }),
    ];
    for shape in shapes {
        let mut app = App::new();
        app.insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins(MovementPlugin);
        app.world_mut().spawn(shape);
        let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));
        for _ in 0..20 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let position = app.world().get::<Position>(player).unwrap().0;
        assert!(position.x < 0.7, "{shape:?}: {position:?}");
    }
}

#[test]
fn changing_or_removing_area_colliders_updates_avian_before_movement() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    let wall = app
        .world_mut()
        .spawn(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(2., 1., 0.),
            Vec3::splat(0.5),
        )))
        .id();
    let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    for _ in 0..8 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    assert!(app.world().get::<Position>(player).unwrap().0.x < 0.7);

    app.world_mut()
        .entity_mut(wall)
        .insert(AreaCollider::Sphere(AreaSphere {
            center: Vec3::new(20., 1., 0.),
            radius: 0.5,
        }));
    app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    for _ in 0..5 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    assert!(app.world().get::<Position>(player).unwrap().0.x > 1.);

    app.world_mut().entity_mut(wall).remove::<AreaCollider>();
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(
        app.world_mut()
            .query::<&avian3d::prelude::RigidBody>()
            .iter(app.world())
            .count(),
        0
    );
    assert!(app.world().get_entity(wall).is_ok());

    app.world_mut()
        .entity_mut(wall)
        .insert(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(2., 1., 0.),
            Vec3::splat(0.5),
        )));
    app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec3::ZERO;
    for _ in 0..8 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    assert!(app.world().get::<Position>(player).unwrap().0.x < 0.7);
    app.world_mut().entity_mut(wall).despawn();
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(
        app.world_mut()
            .query::<&avian3d::prelude::RigidBody>()
            .iter(app.world())
            .count(),
        0
    );
}

#[test]
fn character_can_walk_beneath_an_elevated_scene_landing() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    app.world_mut().spawn(WorldLanding {
        pose: GlobalTransform::from_translation(Vec3::Y * 4.),
        landing: RaisedLanding {
            half_width: 2.6,
            back_z: -9.,
            platform_front_z: -6.,
            ramp_end_z: -3.,
            height: 0.9,
        },
    });
    let player = app
        .world_mut()
        .spawn((
            Character,
            Position(Vec3::new(0., 0., -4.5)),
            MoveIntent(Vec3::X),
        ))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    let position = app.world().get::<Position>(player).unwrap().0;
    assert!(position.x > 0.);
    assert_eq!(position.y, 0.);
}

fn travel(direction: Vec3, ticks: usize, step: f64) -> Vec3 {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(step))
        .add_plugins(MovementPlugin);
    let entity = app
        .world_mut()
        .spawn((
            Character,
            Position::default(),
            MoveIntent(direction),
            Velocity::default(),
        ))
        .id();
    for _ in 0..ticks {
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_secs_f64(step));
        app.world_mut().run_schedule(FixedUpdate);
    }
    app.world().get::<Position>(entity).unwrap().0
}

#[test]
fn speed_is_independent_of_direction_and_tick_size() {
    let straight = travel(Vec3::X, 60, 1.0 / 60.0);
    let diagonal = travel(Vec3::new(1., 0., 1.), 120, 1.0 / 120.0);
    assert!((straight.length() - 3.5).abs() < 0.001);
    assert!((straight.length() - diagonal.length()).abs() < 0.001);
    assert_eq!(travel(Vec3::ZERO, 60, 1.0 / 60.0), Vec3::ZERO);
}

#[test]
fn open_ground_has_no_implicit_position_limit() {
    for direction in [Vec3::X, -Vec3::Z] {
        assert!(travel(direction, 120, 0.1).abs_diff_eq(direction * 42., 0.001));
    }
}

#[test]
fn running_uses_tuned_speed_and_stops_at_boundary() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    let player = app
        .world_mut()
        .spawn((Character, MoveIntent(Vec3::X), RunIntent(true)))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 6.0).abs() < 0.001);
    app.world_mut().resource_mut::<MovementSettings>().run_speed = 8.0;
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 8.0).abs() < 0.001);
    app.world_mut()
        .spawn(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::X * 11.,
            Vec3::ONE,
        )));
    app.world_mut().get_mut::<Position>(player).unwrap().0.x = 9.15;
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(app.world().get::<Velocity>(player).unwrap().0, Vec3::ZERO);
}

#[test]
fn authoritative_facing_tracks_blocked_input_and_resolved_sliding() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    app.world_mut()
        .spawn(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::new(1.4, 1.0, 0.0),
            Vec3::new(0.2, 1.0, 10.0),
        )));
    let player = app.world_mut().spawn((Character, MoveIntent(Vec3::X))).id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    for _ in 0..5 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    assert!(app.world().get::<Velocity>(player).unwrap().0.length() < 0.001);
    assert!(
        app.world()
            .get::<Facing>(player)
            .unwrap()
            .0
            .abs_diff_eq(Vec3::X, 0.001)
    );

    app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec3::ZERO;
    app.world_mut().run_schedule(FixedUpdate);
    assert!(
        app.world()
            .get::<Facing>(player)
            .unwrap()
            .0
            .abs_diff_eq(Vec3::X, 0.001)
    );

    app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec3::new(1.0, 0.0, 1.0);
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world().get::<Velocity>(player).unwrap().0.z > 0.0);
    assert!(
        app.world()
            .get::<Facing>(player)
            .unwrap()
            .0
            .abs_diff_eq(Vec3::Z, 0.001)
    );
}

#[test]
fn obstacles_stop_large_steps_and_allow_sliding() {
    let obstacle = AreaBox::axis_aligned(Vec3::ZERO, Vec3::ONE);
    let stop = move_with_shapes(
        Vec3::new(-5.0, 0., 0.0),
        Vec3::new(10.0, 0., 0.0),
        0.5,
        &[AreaCollider::Box(obstacle)],
    );
    assert!(stop.abs_diff_eq(Vec3::new(-1.5, 0., 0.), 1e-5));
    let slide = move_with_shapes(
        Vec3::new(-2.0, 0., 0.0),
        Vec3::new(2.0, 0., 2.0),
        0.5,
        &[AreaCollider::Box(obstacle)],
    );
    assert!(slide.abs_diff_eq(Vec3::new(-1.5, 0., 2.0), 1e-5));
    let clear = move_with_shapes(
        Vec3::new(-2.0, 0., 2.0),
        Vec3::new(4.0, 0., 0.0),
        0.5,
        &[AreaCollider::Box(obstacle)],
    );
    assert_eq!(clear, Vec3::new(2.0, 0., 2.0));
}

#[test]
fn elevated_box_allows_passing_underneath_and_stops_vertical_sweeps() {
    let bridge = AreaBox::axis_aligned(Vec3::new(0., 3., 0.), Vec3::new(1., 0.25, 1.));
    let sweep = |start, delta| move_with_shapes(start, delta, 0.5, &[AreaCollider::Box(bridge)]);
    assert!(!bridge.blocks(Vec3::ZERO, 0.5));
    assert!(bridge.blocks(Vec3::Y, 0.5));
    assert_eq!(sweep(-Vec3::X * 5., Vec3::X * 10.), Vec3::X * 5.);
    assert!((sweep(Vec3::ZERO, Vec3::Y * 10.).y - (2.75 - BODY_HEIGHT)).abs() < 1e-5);
    assert!((sweep(Vec3::Y * 10., -Vec3::Y * 20.).y - 3.25).abs() < 1e-5);
}

#[test]
fn rotated_box_has_clear_corners_inside_its_world_bounds() {
    let wall = AreaBox {
        center: Vec3::Y,
        half_axes: Mat3::from_rotation_y(FRAC_PI_4) * Mat3::from_diagonal(Vec3::new(3., 1., 0.1)),
    };
    assert!(!wall.blocks(Vec3::new(1.5, 0., 1.5), 0.25));
    assert!(wall.blocks(Vec3::new(1.5, 0., -1.5), 0.25));
    let end = move_with_shapes(
        Vec3::new(-4., 0., -4.),
        Vec3::new(8., 0., 8.),
        0.25,
        &[AreaCollider::Box(wall)],
    );
    assert!(end.x < 0. && end.z < 0.);
}

#[test]
fn avian_sweep_preserves_sheared_box_geometry() {
    let shape = AreaCollider::Box(AreaBox {
        center: Vec3::Y,
        half_axes: Mat3::from_cols(Vec3::X, Vec3::Y, Vec3::new(1., 0., 1.)),
    });
    let end = move_with_shapes(Vec3::new(-3., 0., 0.9), Vec3::X * 3., 0.1, [&shape]);
    assert!(end.x > -0.4 && end.x < 0., "{end:?}");
}

#[test]
fn falling_character_lands_on_a_platform_then_walks_off() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    app.world_mut()
        .spawn(AreaCollider::Box(AreaBox::axis_aligned(
            Vec3::Y * 2.,
            Vec3::new(1., 0.5, 1.),
        )));
    let player = app
        .world_mut()
        .spawn((Character, Position(Vec3::Y * 6.)))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_millis(100));
    for _ in 0..15 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    assert!((app.world().get::<Position>(player).unwrap().0.y - 2.5).abs() < 1e-4);
    app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec3::X;
    for _ in 0..20 {
        app.world_mut().run_schedule(FixedUpdate);
    }
    let pos = app.world().get::<Position>(player).unwrap().0;
    assert!(pos.x > 5. && pos.y.abs() < 1e-4);
}
