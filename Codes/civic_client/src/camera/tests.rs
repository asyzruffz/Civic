use super::*;
use crate::input::PlayerInput;
use civic_game::{Position, RaisedLanding, Terrain};
use std::f32::consts::FRAC_PI_2;

#[test]
fn cameras_follow_explicit_targets_and_only_controlled_camera_rotates() {
    let mut app = App::new();
    app.init_resource::<Terrain>()
        .insert_resource(PlayerInput {
            movement: Vec3::ZERO,
            orbit_delta: 100.0,
            run: false,
        })
        .add_systems(Update, (rotate, follow).chain());
    let first = app
        .world_mut()
        .spawn(Position(Vec3::new(3.0, 0., 4.0)))
        .id();
    let second = app
        .world_mut()
        .spawn(Position(Vec3::new(-4.0, 0., -2.0)))
        .id();
    let camera = app
        .world_mut()
        .spawn((
            OrbitCamera::new(first),
            ControlledCamera,
            Transform::default(),
        ))
        .id();
    let other = app
        .world_mut()
        .spawn((OrbitCamera::new(second), Transform::default()))
        .id();
    app.update();
    assert!((app.world().get::<OrbitCamera>(camera).unwrap().yaw - 0.6).abs() < 0.001);
    assert_eq!(app.world().get::<OrbitCamera>(other).unwrap().yaw, 0.0);
    assert!(
        (app.world().get::<Transform>(other).unwrap().translation - Vec3::new(-4.0, 16.8, 10.0))
            .length()
            < 0.001
    );
    let mut orbit = OrbitCamera::new(first);
    orbit.yaw = FRAC_PI_2;
    assert!((orbit.world_direction(Vec3::NEG_Z) + Vec3::X).length() < 0.001);
}

#[test]
fn camera_follows_elevated_ground() {
    let mut app = App::new();
    app.insert_resource(Terrain(vec![RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    }]))
    .add_systems(Update, follow);
    let player = app
        .world_mut()
        .spawn(Position(Vec3::new(0.0, 0.45, -4.5)))
        .id();
    let camera = app
        .world_mut()
        .spawn((OrbitCamera::new(player), Transform::default()))
        .id();
    app.update();
    let height = app.world().get::<Transform>(camera).unwrap().translation.y;
    assert!((height - 17.25).abs() < 0.0001);
}
