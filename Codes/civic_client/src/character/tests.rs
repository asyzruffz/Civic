use super::*;
use crate::animation::AnimationRequest;
use civic_game::{MoveIntent, Position, RunIntent, Terrain, Velocity};

#[test]
fn animation_uses_resolved_velocity_rather_than_held_movement_intent() {
    let mut app = App::new();
    app.init_resource::<AnimationSpeedSettings>()
        .add_systems(Update, locomotion);
    let owner = app
        .world_mut()
        .spawn((Velocity(Vec3::X), MoveIntent(Vec3::X), RunIntent::default()))
        .id();
    let idle = bevy::animation::graph::AnimationNodeIndex::new(1);
    let walk = bevy::animation::graph::AnimationNodeIndex::new(2);
    let run = bevy::animation::graph::AnimationNodeIndex::new(3);
    let model = app
        .world_mut()
        .spawn((
            Locomotion {
                owner,
                idle,
                walk,
                run,
            },
            AnimationRequest::looping(idle),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        walk
    );
    assert!((app.world().get::<AnimationRequest>(model).unwrap().speed - 1.0 / 2.0).abs() < 0.001);
    app.world_mut().get_mut::<RunIntent>(owner).unwrap().0 = true;
    app.world_mut().get_mut::<Velocity>(owner).unwrap().0 = Vec3::X * 6.0;
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        run
    );
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().speed,
        1.0
    );
    app.world_mut().get_mut::<Velocity>(owner).unwrap().0 = Vec3::ZERO;
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        idle
    );
}

#[test]
fn character_presentation_tracks_ramp_and_landing_height() {
    let mut app = App::new();
    app.insert_resource(Terrain(vec![civic_game::RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    }]))
    .add_systems(Update, synchronize);
    let player = app
        .world_mut()
        .spawn((
            Position(Vec3::new(0.0, 0.45, -4.5)),
            Velocity::default(),
            Transform::default(),
            CharacterView,
        ))
        .id();
    app.update();
    assert!((app.world().get::<Transform>(player).unwrap().translation.y - 0.47).abs() < 0.0001);
    app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec3::new(0., 0.9, -7.0);
    app.update();
    assert!((app.world().get::<Transform>(player).unwrap().translation.y - 0.92).abs() < 0.0001);
}
