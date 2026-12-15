use super::*;

#[test]
fn animation_uses_resolved_velocity_rather_than_held_movement_intent() {
    let mut app = App::new();
    app.add_systems(Update, locomotion);
    let owner = app
        .world_mut()
        .spawn((Velocity(Vec2::X), MoveIntent(Vec2::X)))
        .id();
    let idle = bevy::animation::graph::AnimationNodeIndex::new(1);
    let walk = bevy::animation::graph::AnimationNodeIndex::new(2);
    let model = app
        .world_mut()
        .spawn((
            Locomotion { owner, idle, walk },
            AnimationRequest::looping(idle),
        ))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        walk
    );
    app.world_mut().get_mut::<Velocity>(owner).unwrap().0 = Vec2::ZERO;
    app.update();
    assert_eq!(
        app.world().get::<AnimationRequest>(model).unwrap().node,
        idle
    );
}
