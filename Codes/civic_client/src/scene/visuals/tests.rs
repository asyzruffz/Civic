use bevy::prelude::*;
use civic_game::{SceneInfo, SolidBox, VisualKey};

use super::*;
use bevy::asset::AssetPlugin;
use civic_game::CivicScenePlugin;

#[test]
fn stall_visual_is_owned_by_its_scene_entity_and_follows_its_transform() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        TransformPlugin,
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let owner = app
        .world_mut()
        .spawn((
            VisualKey("props.market-stall".into()),
            SolidBox {
                offset: Vec3::ZERO,
                half_size: Vec3::new(1.2, 0.55, 0.7),
            },
            Transform::from_xyz(3., 0.55, 4.),
            Visibility::default(),
        ))
        .id();
    app.update();
    let parts = app.world().get::<Children>(owner).unwrap()[0];
    assert!(app.world().get::<InheritedVisibility>(parts).is_some());
    let counter = app.world().get::<Children>(parts).unwrap()[0];
    let first = app
        .world()
        .get::<GlobalTransform>(counter)
        .unwrap()
        .translation();
    app.world_mut()
        .get_mut::<Transform>(owner)
        .unwrap()
        .translation
        .x += 5.;
    app.update();
    let moved = app
        .world()
        .get::<GlobalTransform>(counter)
        .unwrap()
        .translation();
    assert!((moved - first).abs_diff_eq(Vec3::X * 5., 1e-5));
    app.world_mut().entity_mut(owner).despawn();
    assert!(app.world().get_entity(counter).is_err());
}

#[test]
fn named_market_sign_resolves_a_model_and_rotation() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let owner = app
        .world_mut()
        .spawn((
            VisualKey("props.sign".into()),
            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            Visibility::default(),
        ))
        .id();
    app.update();
    let child = app.world().get::<Children>(owner).unwrap()[0];
    assert!(app.world().get::<WorldAssetRoot>(child).is_some());
    assert!(
        app.world()
            .get::<Transform>(child)
            .unwrap()
            .rotation
            .abs_diff_eq(Quat::IDENTITY, 1e-5)
    );
}

#[test]
fn separate_ground_scenes_render_the_same_parts_as_the_combined_prefab() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let combined = app
        .world_mut()
        .spawn((
            VisualKey("locations.market.ground".into()),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    let pieces = [
        "grass",
        "roads",
        "sidewalks",
        "paving",
        "markings",
        "boundaries",
    ]
    .map(|name| {
        app.world_mut()
            .spawn((
                VisualKey(format!("locations.market.ground.{name}")),
                Transform::default(),
                Visibility::default(),
            ))
            .id()
    });
    app.update();
    let count = |entity| {
        app.world()
            .get::<Children>(entity)
            .map_or(0, |children| children.len())
    };
    assert!(pieces.iter().all(|entity| count(*entity) > 0));
    assert_eq!(
        count(combined),
        pieces.iter().map(|entity| count(*entity)).sum::<usize>()
    );
}

#[test]
fn boundary_visuals_follow_authored_scene_bounds() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let root = app
        .world_mut()
        .spawn((Transform::default(), Visibility::default()))
        .id();
    app.world_mut().spawn((
        ChildOf(root),
        SceneInfo {
            key: "test".into(),
            version: civic_game::SCENE_VERSION,
            bounds: Some(Vec3::new(20., 10., 30.)),
        },
    ));
    let boundary = app
        .world_mut()
        .spawn((
            ChildOf(root),
            VisualKey("locations.market.ground.boundaries".into()),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    app.update();
    let positions = app
        .world()
        .get::<Children>(boundary)
        .unwrap()
        .iter()
        .map(|e| app.world().get::<Transform>(e).unwrap().translation)
        .collect::<Vec<_>>();
    assert!(positions.contains(&Vec3::new(20., 0.16, 0.)));
    assert!(positions.contains(&Vec3::new(0., 0.16, -30.)));
}

#[test]
fn rail_visuals_use_configuration_for_the_same_collision_shape() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let owners = ["props.rail", "props.rail.back"].map(|key| {
        app.world_mut()
            .spawn((
                VisualKey(key.into()),
                SolidBox {
                    offset: Vec3::ZERO,
                    half_size: Vec3::new(0.08, 1., 3.),
                },
                Transform::default(),
                Visibility::default(),
            ))
            .id()
    });
    app.update();
    let offsets = owners.map(|owner| {
        let child = app.world().get::<Children>(owner).unwrap()[0];
        app.world().get::<Transform>(child).unwrap().translation.y
    });
    assert_eq!(offsets, [-0.48, 0.12]);
}

#[test]
fn loading_proxy_renders_server_collision_bounds() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        SceneVisualsPlugin,
    ))
    .init_resource::<Assets<Mesh>>()
    .init_resource::<Assets<StandardMaterial>>();
    app.finish();
    app.cleanup();
    let proxy = app
        .world_mut()
        .spawn((
            crate::session::scenes::LoadingFootprints(vec![civic_protocol::SceneFootprint {
                center: [3., 2., 1.],
                half_size: [2., 1., 0.5],
            }]),
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    app.update();
    let child = app.world().get::<Children>(proxy).unwrap()[0];
    assert!(app.world().get::<Mesh3d>(child).is_some());
    assert_eq!(
        app.world().get::<Transform>(child).unwrap().translation,
        Vec3::new(3., 2., 1.)
    );
    app.world_mut().entity_mut(proxy).despawn();
    assert!(app.world().get_entity(child).is_err());
}
