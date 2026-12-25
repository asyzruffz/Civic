use super::*;
use bevy::{asset::AssetPlugin, prelude::*};
use civic_game::{AssetRoot, CivicScenePlugin, SolidBox, VisualKey};
use std::f32::consts::PI;

#[test]
fn stall_visual_is_owned_by_its_scene_entity_and_follows_its_transform() {
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
            Transform::from_rotation(Quat::from_rotation_y(PI)),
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
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
    let pieces = ["grass", "roads", "sidewalks", "paving", "markings"].map(|name| {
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
fn curb_visuals_follow_collider_dimensions() {
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
            VisualKey("terrain.curb".into()),
            SolidBox {
                offset: Vec3::Y,
                half_size: Vec3::new(20., 1., 0.11),
            },
            Transform::default(),
            Visibility::default(),
        ))
        .id();
    app.update();
    let world = app.world();
    let child = world.get::<Children>(owner).unwrap()[0];
    let mesh = world
        .resource::<Assets<Mesh>>()
        .get(&world.get::<Mesh3d>(child).unwrap().0)
        .unwrap();
    use bevy::camera::primitives::MeshAabb;
    let size = Vec3::from(mesh.get_aabb().unwrap().half_extents) * 2.;
    assert!(size.abs_diff_eq(Vec3::new(40., 0.32, 0.22), 1e-5));
}

#[test]
fn rail_visuals_use_configuration_for_the_same_collision_shape() {
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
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
            LoadingFootprints(vec![(Vec3::new(3., 2., 1.), Vec3::new(2., 1., 0.5))]),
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

#[test]
fn visual_catalog_reports_invalid_paths_cyclic_includes_and_missing_components() {
    for path in [
        "/outside.glb",
        "other://art.glb",
        "3D/../outside.glb",
        "image.png",
    ] {
        let json =
            format!(r#"{{"item":{{"behavior":"model","model":{{"path":"{path}","scale":1.0}}}}}}"#);
        assert!(VisualCatalog::parse(&json).is_err(), "{path}");
    }
    let cycle = r#"{
        "first":{"behavior":"cuboids","includes":["second"]},
        "second":{"behavior":"cuboids","includes":["first"]}
    }"#;
    assert!(VisualCatalog::parse(cycle).err().unwrap().contains("cycle"));
    let definitions = r#"{
        "edge":{"behavior":"cuboids","primitives":[{"size":[0,1,1],"color":[0,0,0],"position":[0,0,0],"size_from_solid":[2,0,0]}]},
        "wall":{"behavior":"cuboids","includes":["edge"]}
    }"#;
    let catalog = VisualCatalog::parse(definitions).unwrap();
    let mut world = World::new();
    let mut wall = world.spawn(VisualKey("wall".into()));
    assert!(
        catalog
            .validate_entity(wall.as_readonly())
            .unwrap_err()
            .contains("SolidBox")
    );
    wall.insert(SolidBox {
        offset: Vec3::ZERO,
        half_size: Vec3::ONE,
    });
    catalog.validate_entity(wall.as_readonly()).unwrap();
}

#[test]
fn character_skins_require_project_png_paths() {
    for path in [
        "../shared.png",
        "file://skin.png",
        "/skin.png",
        "texture.glb",
    ] {
        let json = format!(r#"{{"person":{{"behavior":"character","skin":"{path}"}}}}"#);
        assert!(VisualCatalog::parse(&json).is_err(), "{path}");
    }
    let catalog =
        VisualCatalog::parse(r#"{"person":{"behavior":"character","skin":"missing.png"}}"#)
            .unwrap();
    let mut world = World::new();
    let person = world.spawn(VisualKey("person".into()));
    assert!(
        catalog
            .validate_entity(person.as_readonly())
            .unwrap_err()
            .contains("missing.png")
    );
}

#[test]
fn merebridge_loads_its_complete_visual_hierarchy() {
    use bevy::{
        gltf::GltfPlugin,
        image::{CompressedImageFormats, ImageLoader},
        mesh::MeshPlugin,
    };
    use civic_game::{Placement, SceneError, SceneInstance, SceneRequest};
    use std::time::{Duration, Instant};

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let mut app = App::new();
    app.insert_resource(root.clone())
        .add_plugins((
            MinimalPlugins,
            root.asset_plugin(),
            TransformPlugin,
            MeshPlugin,
            GltfPlugin::default(),
            CivicScenePlugin,
            SceneVisualsPlugin,
        ))
        .init_asset::<Image>()
        .register_asset_loader(ImageLoader::new(CompressedImageFormats::NONE))
        .init_asset::<StandardMaterial>()
        .init_asset::<AnimationClip>();
    app.finish();
    app.cleanup();
    let city = app
        .world_mut()
        .spawn((
            SceneRequest::for_client("locations.merebridge", Placement::default()),
            Visibility::default(),
        ))
        .id();
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        app.update();
        let world = app.world();
        if let Some(err) = world.get::<SceneError>(city) {
            panic!("{err}");
        }
        if world.get::<SceneInstance>(city).is_some() && visuals_ready(world, city).unwrap() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Merebridge models did not finish loading"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    let world = app.world_mut();
    assert!(world.query::<&Mesh3d>().iter(world).count() > 3000);
}
