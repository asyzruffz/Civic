use super::*;
use crate::animation::AnimationRequest;
use bevy::animation::graph::AnimationNodeIndex;
use civic_game::{Facing, MoveIntent, Position, RaisedLanding, RunIntent, Terrain, Velocity};

#[test]
fn animation_uses_resolved_velocity_rather_than_held_movement_intent() {
    let mut app = App::new();
    app.init_resource::<AnimationSpeedSettings>()
        .add_systems(Update, locomotion);
    let owner = app
        .world_mut()
        .spawn((Velocity(Vec3::X), MoveIntent(Vec3::X), RunIntent::default()))
        .id();
    let idle = AnimationNodeIndex::new(1);
    let walk = AnimationNodeIndex::new(2);
    let run = AnimationNodeIndex::new(3);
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
    app.insert_resource(Terrain(vec![RaisedLanding {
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
            Facing::default(),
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

#[test]
fn presentation_uses_authoritative_facing_not_local_input() {
    let mut app = App::new();
    app.add_systems(Update, synchronize);
    let position = Vec3::new(2.0, 0.0, 3.0);
    let player = app
        .world_mut()
        .spawn((
            Position(position),
            Velocity::default(),
            MoveIntent(Vec3::NEG_Z),
            Facing(Vec3::X),
            Transform::default(),
            CharacterView,
        ))
        .id();
    app.update();
    let transform = app.world().get::<Transform>(player).unwrap();
    assert!((transform.rotation * Vec3::Z - Vec3::X).length() < 0.001);
    assert_eq!(transform.translation, position + Vec3::Y * 0.02);

    app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec3::ZERO;
    app.update();
    let facing = app.world().get::<Transform>(player).unwrap().rotation * Vec3::Z;
    assert!((facing - Vec3::X).length() < 0.001);

    // The presentation follows the replicated direction even if local input disagrees.
    app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec3::X;
    app.world_mut().get_mut::<Facing>(player).unwrap().0 = Vec3::NEG_Z;
    app.update();
    let facing = app.world().get::<Transform>(player).unwrap().rotation * Vec3::Z;
    assert!((facing - Vec3::NEG_Z).length() < 0.001);
}

#[test]
fn skin_follows_late_model_spawn_and_keeps_the_shared_material_intact() {
    use bevy::gltf::GltfMaterialName;
    let mut app = App::new();
    app.init_resource::<Assets<StandardMaterial>>()
        .init_resource::<Assets<Image>>()
        .add_systems(Update, apply_skins);
    let base = app
        .world_mut()
        .resource_mut::<Assets<StandardMaterial>>()
        .add(StandardMaterial {
            perceptual_roughness: 0.74,
            ..default()
        });
    let [first, second] = [0, 1].map(|_| {
        app.world_mut()
            .resource_mut::<Assets<Image>>()
            .add(Image::default())
    });
    let root = app
        .world_mut()
        .spawn(CharacterSkin(Some(first.clone())))
        .id();
    app.update();
    let body = app.world_mut().spawn(ChildOf(root)).id();
    let [shirt, accessory] = ["skin", "other"].map(|name| {
        app.world_mut()
            .spawn((
                ChildOf(body),
                GltfMaterialName(name.into()),
                MeshMaterial3d(base.clone()),
            ))
            .id()
    });
    let handle = |app: &App, entity| {
        app.world()
            .get::<MeshMaterial3d<StandardMaterial>>(entity)
            .unwrap()
            .0
            .clone()
    };
    for (i, skin) in [first, second].into_iter().enumerate() {
        if i == 1 {
            app.world_mut()
                .entity_mut(root)
                .insert(CharacterSkin(Some(skin.clone())));
        }
        app.update();
        let materials = app.world().resource::<Assets<StandardMaterial>>();
        let applied = materials.get(&handle(&app, shirt)).unwrap();
        assert_eq!(applied.base_color_texture.as_ref(), Some(&skin));
        assert_eq!(applied.perceptual_roughness, 0.74);
        assert!(materials.get(&base).unwrap().base_color_texture.is_none());
        assert_eq!(handle(&app, accessory), base);
    }
    app.world_mut().entity_mut(root).insert(CharacterSkin(None));
    app.update();
    assert_eq!(handle(&app, shirt), base);
}
