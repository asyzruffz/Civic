use super::*;

#[test]
fn animation_uses_resolved_velocity_rather_than_held_movement_intent() {
    let mut app = App::new();
    app.init_resource::<AnimationSpeedSettings>()
        .add_systems(Update, locomotion);
    let owner = app
        .world_mut()
        .spawn((Velocity(Vec2::X), MoveIntent(Vec2::X), RunIntent::default()))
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
    app.world_mut().get_mut::<Velocity>(owner).unwrap().0 = Vec2::X * 6.0;
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        run
    );
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().speed,
        1.0
    );
    app.world_mut().get_mut::<Velocity>(owner).unwrap().0 = Vec2::ZERO;
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        idle
    );
}
