use super::*;
use bevy::animation::{AnimatedBy, AnimationTargetId};

#[test]
fn rigs_bind_separate_hierarchies_and_do_not_restart_unchanged_requests() {
    let mut app = App::new();
    app.add_plugins(AnimationPlaybackPlugin);
    let idle = AnimationNodeIndex::new(1);
    let walk = AnimationNodeIndex::new(2);
    let first = app
        .world_mut()
        .spawn((
            AnimationRig {
                graph: Handle::default(),
                root_name: "Root".into(),
            },
            AnimationRequest::looping(idle),
        ))
        .id();
    let second = app
        .world_mut()
        .spawn((
            AnimationRig {
                graph: Handle::default(),
                root_name: "Root".into(),
            },
            AnimationRequest::looping(idle),
        ))
        .id();
    let wrapper = app
        .world_mut()
        .spawn((Name::new("ImportedScene"), ChildOf(first)))
        .id();
    let root = app
        .world_mut()
        .spawn((Name::new("Root"), ChildOf(wrapper)))
        .id();
    let joint = app
        .world_mut()
        .spawn((Name::new("Hips"), ChildOf(root)))
        .id();
    let other = app
        .world_mut()
        .spawn((Name::new("Root"), ChildOf(second)))
        .id();
    app.update();
    assert_eq!(
        app.world().get::<AnimationTargetId>(joint).unwrap(),
        &AnimationTargetId::from_iter(["Root", "Hips"])
    );
    assert_eq!(app.world().get::<AnimatedBy>(joint).unwrap().0, first);
    assert_eq!(app.world().get::<AnimatedBy>(other).unwrap().0, second);
    app.world_mut()
        .get_mut::<AnimationPlayer>(first)
        .unwrap()
        .animation_mut(idle)
        .unwrap()
        .set_seek_time(0.4);
    app.update();
    assert_eq!(
        app.world()
            .get::<AnimationPlayer>(first)
            .unwrap()
            .animation(idle)
            .unwrap()
            .seek_time(),
        0.4
    );
    app.world_mut()
        .get_mut::<AnimationRequest>(first)
        .unwrap()
        .speed = 1.75;
    app.update();
    let active = app
        .world()
        .get::<AnimationPlayer>(first)
        .unwrap()
        .animation(idle)
        .unwrap();
    assert_eq!(active.seek_time(), 0.4);
    assert_eq!(active.speed(), 1.75);
    *app.world_mut().get_mut::<AnimationRequest>(first).unwrap() = AnimationRequest::looping(walk);
    app.update();
    assert!(
        app.world()
            .get::<AnimationPlayer>(first)
            .unwrap()
            .is_playing_animation(walk)
    );
    assert!(
        !app.world()
            .get::<AnimationPlayer>(second)
            .unwrap()
            .is_playing_animation(walk)
    );
    app.world_mut().entity_mut(first).despawn();
    assert!(app.world().get_entity(joint).is_err());
}
