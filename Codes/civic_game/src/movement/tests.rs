use super::*;

use crate::{AreaObstacle, Character, Position};
use bevy::prelude::*;

#[test]
fn character_can_walk_beneath_an_elevated_scene_landing() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    app.world_mut().spawn(crate::WorldLanding {
        pose: GlobalTransform::from_translation(Vec3::Y * 4.),
        landing: crate::RaisedLanding {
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
        .advance_by(std::time::Duration::from_millis(100));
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
            .advance_by(std::time::Duration::from_secs_f64(step));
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
fn stops_at_both_corners() {
    assert_eq!(
        travel(Vec3::new(1., 0., 1.), 1000, 0.1),
        Vec3::new(9.15, 0., 9.15)
    );
    assert_eq!(
        travel(-Vec3::new(1., 0., 1.), 1000, 0.1),
        Vec3::new(-9.15, 0., -9.15)
    );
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
        .advance_by(std::time::Duration::from_millis(100));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 6.0).abs() < 0.001);
    app.world_mut().resource_mut::<MovementSettings>().run_speed = 8.0;
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Velocity>(player).unwrap().0.x - 8.0).abs() < 0.001);
    app.world_mut().get_mut::<Position>(player).unwrap().0.x = 9.15;
    app.world_mut().run_schedule(FixedUpdate);
    assert_eq!(app.world().get::<Velocity>(player).unwrap().0, Vec3::ZERO);
}

#[test]
fn obstacles_stop_large_steps_and_allow_sliding() {
    let obstacle = AreaObstacle::axis_aligned(Vec3::ZERO, Vec3::ONE);
    let limit = Vec3::splat(20.0);
    let stop = move_with_obstacles(
        Vec3::new(-5.0, 0., 0.0),
        Vec3::new(10.0, 0., 0.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert!(stop.abs_diff_eq(Vec3::new(-1.5, 0., 0.), 1e-5));
    let slide = move_with_obstacles(
        Vec3::new(-2.0, 0., 0.0),
        Vec3::new(2.0, 0., 2.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert_eq!(slide, Vec3::new(-1.5, 0., 2.0));
    let clear = move_with_obstacles(
        Vec3::new(-2.0, 0., 2.0),
        Vec3::new(4.0, 0., 0.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert_eq!(clear, Vec3::new(2.0, 0., 2.0));
}

#[test]
fn elevated_box_allows_passing_underneath_and_stops_vertical_sweeps() {
    let bridge = AreaObstacle::axis_aligned(Vec3::new(0., 3., 0.), Vec3::new(1., 0.25, 1.));
    let sweep = |start, delta| move_with_obstacles(start, delta, Vec3::splat(50.), 0.5, &[bridge]);
    assert!(!bridge.blocks(Vec3::ZERO, 0.5));
    assert!(bridge.blocks(Vec3::Y, 0.5));
    assert_eq!(sweep(-Vec3::X * 5., Vec3::X * 10.), Vec3::X * 5.);
    assert!((sweep(Vec3::ZERO, Vec3::Y * 10.).y - (2.75 - BODY_HEIGHT)).abs() < 1e-5);
    assert!((sweep(Vec3::Y * 10., -Vec3::Y * 20.).y - 3.25).abs() < 1e-5);
}

#[test]
fn rotated_box_has_clear_corners_inside_its_world_bounds() {
    let wall = AreaObstacle {
        center: Vec3::Y,
        half_axes: Mat3::from_rotation_y(std::f32::consts::FRAC_PI_4)
            * Mat3::from_diagonal(Vec3::new(3., 1., 0.1)),
    };
    assert!(!wall.blocks(Vec3::new(1.5, 0., 1.5), 0.25));
    assert!(wall.blocks(Vec3::new(1.5, 0., -1.5), 0.25));
    let end = move_with_obstacles(
        Vec3::new(-4., 0., -4.),
        Vec3::new(8., 0., 8.),
        Vec3::splat(10.),
        0.25,
        &[wall],
    );
    assert!(end.x < 0. && end.z < 0.);
}

#[test]
fn falling_character_lands_on_a_platform_then_walks_off() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    app.world_mut().spawn(AreaObstacle::axis_aligned(
        Vec3::Y * 2.,
        Vec3::new(1., 0.5, 1.),
    ));
    let player = app
        .world_mut()
        .spawn((Character, Position(Vec3::Y * 6.)))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(std::time::Duration::from_millis(100));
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
