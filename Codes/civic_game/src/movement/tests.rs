use super::*;

use crate::{AreaObstacle, Character, Position};
use bevy::prelude::*;

fn travel(direction: Vec2, ticks: usize, step: f64) -> Vec2 {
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
    let straight = travel(Vec2::X, 60, 1.0 / 60.0);
    let diagonal = travel(Vec2::ONE, 120, 1.0 / 120.0);
    assert!((straight.length() - 3.5).abs() < 0.001);
    assert!((straight.length() - diagonal.length()).abs() < 0.001);
    assert_eq!(travel(Vec2::ZERO, 60, 1.0 / 60.0), Vec2::ZERO);
}

#[test]
fn stops_at_both_corners() {
    assert_eq!(travel(Vec2::ONE, 1000, 0.1), Vec2::splat(9.15));
    assert_eq!(travel(-Vec2::ONE, 1000, 0.1), Vec2::splat(-9.15));
}

#[test]
fn running_uses_tuned_speed_and_stops_at_boundary() {
    let mut app = App::new();
    app.insert_resource(Time::<Fixed>::from_seconds(0.1))
        .add_plugins(MovementPlugin);
    let player = app
        .world_mut()
        .spawn((Character, MoveIntent(Vec2::X), RunIntent(true)))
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
    assert_eq!(app.world().get::<Velocity>(player).unwrap().0, Vec2::ZERO);
}

#[test]
fn obstacles_stop_large_steps_and_allow_sliding() {
    let obstacle = AreaObstacle {
        center: Vec2::ZERO,
        half_size: Vec2::ONE,
    };
    let limit = Vec2::splat(20.0);
    let stop = move_with_obstacles(
        Vec2::new(-5.0, 0.0),
        Vec2::new(10.0, 0.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert_eq!(stop, Vec2::new(-1.5, 0.0));
    let slide = move_with_obstacles(
        Vec2::new(-2.0, 0.0),
        Vec2::new(2.0, 2.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert_eq!(slide, Vec2::new(-1.5, 2.0));
    let clear = move_with_obstacles(
        Vec2::new(-2.0, 2.0),
        Vec2::new(4.0, 0.0),
        limit,
        0.5,
        &[obstacle],
    );
    assert_eq!(clear, Vec2::new(2.0, 2.0));
}
