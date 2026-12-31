use bevy::{
    asset::{
        AssetPlugin,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    },
    prelude::*,
};
use civic_game::{Interaction as GameInteraction, *};
use std::{
    f32::consts::FRAC_PI_2,
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures");

fn market() -> App {
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: ASSETS.into(),
            ..default()
        },
        CivicScenePlugin,
        MovementPlugin,
    ));
    app.finish();
    app.cleanup();
    app
}

fn wait(app: &mut App, ticket: Entity) -> Result<(), SceneError> {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if let Some(error) = app.world().get::<SceneError>(ticket) {
            return Err(error.clone());
        }
        if app.world().get::<SceneInstance>(ticket).is_some() {
            return Ok(());
        }
        assert!(Instant::now() < deadline, "scene request timed out");
        thread::sleep(Duration::from_millis(1));
    }
}

fn spawn(app: &mut App, key: &str, pose: Placement) -> Entity {
    let ticket = app.world_mut().spawn(SceneRequest::new(key, pose)).id();
    wait(app, ticket).unwrap();
    ticket
}

fn save(app: &App, root: Entity) -> String {
    let world = app.world();
    world
        .resource::<SceneSchema>()
        .serialize(world, world.get::<Children>(root).unwrap().iter())
        .unwrap()
}

#[test]
fn perimeter_solids_stop_movement_at_each_inner_face() {
    let mut app = market();
    let root = spawn(&mut app, "locations.market.perimeter", Placement::default());
    let radius = app
        .world()
        .resource::<CharacterCollision>()
        .clearance_radius;
    for (name, direction) in [
        ("north", -Vec3::Z),
        ("east", Vec3::X),
        ("south", Vec3::Z),
        ("west", -Vec3::X),
    ] {
        let wall = SceneInstance::find(app.world(), root, name).unwrap();
        let solid = app.world().get::<AreaCollider>(wall).unwrap().bounds_box();
        let edge = solid.center.dot(direction) - solid.bounds().dot(direction.abs());
        assert!((edge - 38.).abs() < 1e-4);
        let player = app
            .world_mut()
            .spawn((
                Character,
                Position(direction * (edge - 1.)),
                MoveIntent(direction),
                RunIntent(true),
            ))
            .id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(500));
        app.world_mut().run_schedule(FixedUpdate);
        let end = app.world().get::<Position>(player).unwrap().0;
        assert!(
            end.abs_diff_eq(direction * (edge - radius), 1e-4),
            "{name} ended at {end}"
        );
        app.world_mut().entity_mut(player).despawn();
    }
}

#[test]
fn linked_copies_share_assets_but_own_their_entities_and_collision() {
    let mut app = market();
    let root = spawn(
        &mut app,
        "locations.market.row",
        Placement {
            translation: Vec3::new(1.0, 0., 2.0),
            rotation_degrees: Vec3::Y * 90.,
            ..default()
        },
    );
    let find = |id| SceneInstance::find(app.world(), root, id).unwrap();
    let east = find("east");
    let west = find("west");
    let left = find("west/counter");
    let right = find("east/counter");
    assert_ne!(left, right);
    assert_eq!(
        app.world().get::<SceneInstance>(east).unwrap().handle,
        app.world().get::<SceneInstance>(west).unwrap().handle
    );
    let shape = app.world().get::<AreaCollider>(left).unwrap().bounds_box();
    let local = app.world().get::<SolidBox>(left).unwrap();
    let center =
        Vec3::new(1., 0., 8.4) + Vec3::new(local.offset.z, local.offset.y, -local.offset.x);
    assert!(shape.center.abs_diff_eq(center, 1e-5));
    assert!(shape.bounds().abs_diff_eq(local.half_size.zyx(), 1e-5));
    let stop = center.x
        - local.half_size.z
        - app
            .world()
            .resource::<CharacterCollision>()
            .clearance_radius;
    assert!(
        app.world()
            .get::<Position>(right)
            .unwrap()
            .0
            .abs_diff_eq(Vec3::new(1., 0., -4.4), 1e-5)
    );
    assert!(
        app.world()
            .get::<ScenePose>(find("west/vendor"))
            .unwrap()
            .0
            .translation()
            .abs_diff_eq(Vec3::new(1. - 1.8, 0., 8.4), 1e-5)
    );
    assert_eq!(
        save(&app, root),
        include_str!("../../fixtures/Scenes/Locations/Market/row.scn.ron")
            .replace("\r\n", "\n")
            .trim_end()
    );
    assert_eq!(
        save(&app, west),
        include_str!("../../fixtures/Scenes/Props/stall.scn.ron")
            .replace("\r\n", "\n")
            .trim_end()
    );

    let player = app
        .world_mut()
        .spawn((
            Character,
            Position(Vec3::new(-4., 0., 8.4)),
            MoveIntent(Vec3::X),
        ))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_secs(2));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Position>(player).unwrap().0.x - stop).abs() < 0.001);
    app.world_mut().entity_mut(west).despawn();
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world().get::<Position>(player).unwrap().0.x > 1.);
    assert!(app.world().get_entity(left).is_err());
    assert!(app.world().get::<AreaCollider>(right).is_some());
    app.world_mut().entity_mut(root).despawn();
    assert!(app.world().get_entity(right).is_err());
}

#[test]
fn overlapping_scene_can_load_without_selecting_spawn() {
    let mut app = market();
    app.world_mut()
        .spawn((Character, Position(Vec3::new(6.4, 0., 0.))));
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::new(
            "locations.market.row",
            Placement::default(),
        ))
        .id();
    assert!(wait(&mut app, ticket).is_ok());
}

#[test]
fn cancelled_request_cannot_spawn_later() {
    let mut app = market();
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::new("props.stall", Placement::default()))
        .id();
    app.update();
    app.world_mut().entity_mut(ticket).despawn();
    let second = spawn(&mut app, "props.stall", Placement::default());
    assert!(app.world().get::<SceneInstance>(second).is_some());
    assert_eq!(
        app.world_mut()
            .query::<&AreaCollider>()
            .iter(app.world())
            .count(),
        1
    );
}

#[test]
fn dynamic_attachment_uses_socket_pose_and_releases_the_last_handle() {
    let mut app = market();
    let root = spawn(
        &mut app,
        "props.stall",
        Placement {
            translation: Vec3::new(3., 0., 2.),
            rotation_degrees: Vec3::Y * 90.,
            ..default()
        },
    );
    let socket = SceneInstance::find(app.world(), root, "vendor").unwrap();
    let attach = |app: &mut App| {
        app.world_mut()
            .spawn((
                ChildOf(socket),
                SceneRequest::new(
                    "props.stall",
                    Placement {
                        translation: Vec3::new(0., 0., -5.),
                        rotation_degrees: Vec3::Y * 270.,
                        ..default()
                    },
                ),
            ))
            .id()
    };
    let first = attach(&mut app);
    wait(&mut app, first).unwrap();
    let child = SceneInstance::find(app.world(), first, "counter").unwrap();
    let pose = app.world().get::<ScenePose>(child).unwrap().0;
    assert!(
        pose.to_matrix().abs_diff_eq(
            Placement {
                translation: Vec3::new(-3.8, 0., 2.),
                rotation_degrees: Vec3::Y * 0.,
                ..default()
            }
            .transform()
            .to_matrix(),
            1e-5
        )
    );
    let duplicate = attach(&mut app);
    assert!(
        wait(&mut app, duplicate)
            .unwrap_err()
            .reason
            .contains("occupied")
    );
    // Fingerprinting temporarily owns every catalog asset, independently of scene instances.
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        match app.world().resource::<SceneContent>() {
            SceneContent::Ready(_) => break,
            SceneContent::Failed(error) => panic!("catalog fingerprint failed: {error}"),
            SceneContent::Loading => {}
        }
        assert!(Instant::now() < deadline, "catalog fingerprint timed out");
        thread::sleep(Duration::from_millis(1));
    }
    let id = app.world().get::<SceneInstance>(root).unwrap().handle.id();
    app.world_mut().entity_mut(root).despawn();
    assert!(app.world().get_entity(child).is_err());
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if !app.world().resource::<Assets<DynamicWorld>>().contains(id) {
            break;
        }
        assert!(Instant::now() < deadline, "scene asset was not released");
        thread::sleep(Duration::from_millis(1));
    }
}

fn memory_app() -> (App, Dir) {
    let files = Dir::default();
    let root = files.clone();
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: root.clone() })),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin));
    app.finish();
    app.cleanup();
    (app, files)
}

fn document(key: &str) -> (World, Entity) {
    let mut world = World::new();
    let id = world
        .spawn(SceneInfo {
            key: key.into(),
            version: SCENE_VERSION,
        })
        .id();
    (world, id)
}

#[test]
fn capsule_scene_round_trips_and_instantiates_in_both_modes() {
    let (mut app, files) = memory_app();
    let (mut doc, metadata) = document("test.capsule");
    let entity = doc
        .spawn((
            LocalId("solid".into()),
            Placement::default(),
            SolidCapsule {
                offset: Vec3::Y,
                radius: 0.5,
                half_segment: 1.,
            },
        ))
        .id();
    let source = app
        .world()
        .resource::<SceneSchema>()
        .serialize(&doc, [metadata, entity])
        .unwrap();
    files.insert_asset_text("capsule.scn.ron".as_ref(), &source);
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("test.capsule", "capsule.scn.ron")
        .unwrap();
    let pose = Placement {
        translation: Vec3::new(3., 1., 2.),
        rotation_degrees: Vec3::Z * 90.,
        scale: Vec3::splat(2.),
    };
    let server = spawn(&mut app, "test.capsule", pose);
    let solid = SceneInstance::find(app.world(), server, "solid").unwrap();
    let AreaCollider::Capsule(capsule) = app.world().get::<AreaCollider>(solid).unwrap() else {
        panic!("expected capsule")
    };
    assert!((capsule.radius - 1.).abs() < 1e-5);
    assert!(
        (capsule.b - capsule.a)
            .normalize()
            .abs_diff_eq(-Vec3::X, 1e-5)
    );
    assert_eq!(save(&app, server), source);
    let client = app
        .world_mut()
        .spawn(SceneRequest::for_client("test.capsule", pose))
        .id();
    wait(&mut app, client).unwrap();
    let client_solid = SceneInstance::find(app.world(), client, "solid").unwrap();
    assert!(app.world().get::<SolidCapsule>(client_solid).is_some());
    assert!(app.world().get::<AreaCollider>(client_solid).is_none());
    let invalid = app
        .world_mut()
        .spawn(SceneRequest::new(
            "test.capsule",
            Placement {
                scale: Vec3::new(1., 2., 1.),
                ..default()
            },
        ))
        .id();
    assert!(
        wait(&mut app, invalid)
            .unwrap_err()
            .reason
            .contains("uniformly scaled")
    );
}

#[test]
fn capsule_validation_rejects_invalid_dimensions_and_multiple_shapes() {
    let (app, _) = memory_app();
    let (mut doc, metadata) = document("test.capsule");
    let entity = doc
        .spawn((
            LocalId("solid".into()),
            Placement::default(),
            SolidCapsule {
                offset: Vec3::ZERO,
                radius: 0.,
                half_segment: 1.,
            },
        ))
        .id();
    let schema = app.world().resource::<SceneSchema>();
    assert!(schema.serialize(&doc, [metadata, entity]).is_err());
    doc.get_mut::<SolidCapsule>(entity).unwrap().radius = 0.5;
    doc.get_mut::<SolidCapsule>(entity).unwrap().half_segment = -1.;
    assert!(schema.serialize(&doc, [metadata, entity]).is_err());
    doc.get_mut::<SolidCapsule>(entity).unwrap().half_segment = 1.;
    doc.entity_mut(entity).insert(SolidBox {
        offset: Vec3::ZERO,
        half_size: Vec3::ONE,
    });
    assert!(schema.serialize(&doc, [metadata, entity]).is_err());
}

#[test]
fn scene_collider_query_includes_boxes_capsules_and_spheres() {
    let (mut app, files) = memory_app();
    let (mut doc, metadata) = document("test.shapes");
    let box_id = doc
        .spawn((
            LocalId("box".into()),
            Placement::default(),
            SolidBox {
                offset: Vec3::ZERO,
                half_size: Vec3::ONE,
            },
        ))
        .id();
    let capsule_id = doc
        .spawn((
            LocalId("capsule".into()),
            Placement {
                translation: Vec3::X * 5.,
                ..default()
            },
            SolidCapsule {
                offset: Vec3::Y,
                radius: 0.5,
                half_segment: 1.,
            },
        ))
        .id();
    let sphere_id = doc
        .spawn((
            LocalId("sphere".into()),
            Placement {
                translation: Vec3::X * 10.,
                ..default()
            },
            SolidSphere {
                offset: Vec3::Y,
                radius: 1.,
            },
        ))
        .id();
    doc.get_mut::<SolidSphere>(sphere_id).unwrap().radius = 0.;
    assert!(
        app.world()
            .resource::<SceneSchema>()
            .serialize(&doc, [metadata, box_id, capsule_id, sphere_id])
            .is_err()
    );
    doc.get_mut::<SolidSphere>(sphere_id).unwrap().radius = 1.;
    doc.entity_mut(sphere_id).insert(SolidBox {
        offset: Vec3::ZERO,
        half_size: Vec3::ONE,
    });
    assert!(
        app.world()
            .resource::<SceneSchema>()
            .serialize(&doc, [metadata, box_id, capsule_id, sphere_id])
            .is_err()
    );
    doc.entity_mut(sphere_id).remove::<SolidBox>();
    let source = app
        .world()
        .resource::<SceneSchema>()
        .serialize(&doc, [metadata, box_id, capsule_id, sphere_id])
        .unwrap();
    files.insert_asset_text("shapes.scn.ron".as_ref(), &source);
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("test.shapes", "shapes.scn.ron")
        .unwrap();
    let root = spawn(&mut app, "test.shapes", Placement::default());
    let mut query = app.world_mut().query::<&AreaCollider>();
    let colliders = query.iter(app.world()).copied().collect::<Vec<_>>();
    assert_eq!(colliders.len(), 3);
    assert!(colliders.iter().any(|c| matches!(c, AreaCollider::Box(_))));
    assert!(
        colliders
            .iter()
            .any(|c| matches!(c, AreaCollider::Capsule(_)))
    );
    assert!(
        colliders
            .iter()
            .any(|c| matches!(c, AreaCollider::Sphere(_)))
    );
    assert!(
        app.world()
            .get::<AreaCollider>(SceneInstance::find(app.world(), root, "sphere").unwrap())
            .unwrap()
            .blocks(Vec3::new(10., 0., 0.), 0.2)
    );
}

#[test]
fn authored_district_composes_nested_poses_without_serializing_runtime_state() {
    let (mut app, files) = memory_app();
    let (mut district, metadata) = document("test");
    let arrival = district
        .spawn((
            LocalId("arrival".into()),
            PlayerSpawn,
            Placement::default(),
            Position(Vec3::ONE),
        ))
        .id();
    let row = district
        .spawn((
            LocalId("row".into()),
            Placement {
                translation: Vec3::new(3., 0., 0.),
                rotation_degrees: Vec3::Y * 90.,
                ..default()
            },
            SceneRef {
                key: "locations.market.row".into(),
            },
        ))
        .id();
    let source = app
        .world()
        .resource::<SceneSchema>()
        .serialize(&district, [metadata, arrival, row])
        .unwrap();
    assert!(!source.contains("Position"));
    files.insert_asset_text("district.scn.ron".as_ref(), &source);
    files.insert_asset_text(
        "Scenes/Locations/Market/row.scn.ron".as_ref(),
        include_str!("../../fixtures/Scenes/Locations/Market/row.scn.ron"),
    );
    files.insert_asset_text(
        "Scenes/Props/stall.scn.ron".as_ref(),
        include_str!("../../fixtures/Scenes/Props/stall.scn.ron"),
    );
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("test", "district.scn.ron")
        .unwrap();
    let root = spawn(
        &mut app,
        "test",
        Placement {
            translation: Vec3::new(1., 0., 2.),
            rotation_degrees: Vec3::Y * 90.,
            ..default()
        },
    );
    let counter = SceneInstance::find(app.world(), root, "row/west/counter").unwrap();
    let pose = app.world().get::<ScenePose>(counter).unwrap().0;
    assert!(
        pose.to_matrix().abs_diff_eq(
            Placement {
                translation: Vec3::new(7.4, 0., -1.),
                rotation_degrees: Vec3::Y * 180.,
                ..default()
            }
            .transform()
            .to_matrix(),
            1e-5
        )
    );
    assert_eq!(save(&app, root), source);
}

#[test]
fn cycles_and_unresolved_references_fail_without_spawning_siblings() {
    let row = include_str!("../../fixtures/Scenes/Locations/Market/row.scn.ron");
    for (key, reason) in [
        ("locations.market.row", "cycle"),
        ("unknown", "unknown scene"),
        ("props.stall", "stall.scn.ron"),
    ] {
        let (mut app, files) = memory_app();
        files.insert_asset_text(
            "Scenes/Locations/Market/row.scn.ron".as_ref(),
            &row.replace("props.stall", key),
        );
        let ticket = app
            .world_mut()
            .spawn(SceneRequest::new("locations.market.row", default()))
            .id();
        let error = wait(&mut app, ticket).unwrap_err();
        assert!(error.path.contains("locations.market.row/east"), "{error}");
        assert!(error.reason.contains(reason), "{error}");
        assert!(app.world().get::<Children>(ticket).is_none());
        assert!(app.world().get::<SceneRequest>(ticket).is_none());
    }
}

#[test]
fn invalid_content_is_rejected_at_the_loading_boundary() {
    let stall = include_str!("../../fixtures/Scenes/Props/stall.scn.ron");
    for (from, to, reason) in [
        ("version: 1", "version: 99", "version"),
        ("props.stall", "wrong.key", "declares"),
        ("4294967291", "4294967292", "numeric file key"),
        ("vendor", "counter", "duplicate LocalId"),
        ("scale: (1.0,", "scale: (0.0,", "Placement"),
        ("half_size: (", "half_size: (-", "SolidBox"),
        (
            "resources: {}",
            "resources: {\"civic::scene::LocalId\": (\"unexpected\")}",
            "resources",
        ),
    ] {
        assert!(stall.contains(from), "fixture has no {from}");
        let (mut app, files) = memory_app();
        files.insert_asset_text(
            "Scenes/Props/stall.scn.ron".as_ref(),
            &stall.replace(from, to),
        );
        let ticket = app
            .world_mut()
            .spawn(SceneRequest::new("props.stall", default()))
            .id();
        let error = wait(&mut app, ticket).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
        assert!(app.world().get::<SceneInstance>(ticket).is_none());
    }
}

#[test]
fn rotated_child_under_nonuniform_scale_keeps_its_full_affine_transform() {
    let (mut app, files) = memory_app();
    let (mut world, info) = document("tilted");
    let local = Placement {
        translation: Vec3::new(-1., 4., 3.),
        rotation_degrees: Vec3::new(25., -12., 57.),
        scale: Vec3::new(0.7, 2., 1.1),
    };
    let link = world
        .spawn((
            LocalId("stall".into()),
            local,
            SceneRef {
                key: "props.stall".into(),
            },
        ))
        .id();
    let schema = app.world().resource::<SceneSchema>();
    let source = schema.serialize(&world, [info, link]).unwrap();
    let stall = include_str!("../../fixtures/Scenes/Props/stall.scn.ron");
    files.insert_asset_text("tilted.scn.ron".as_ref(), &source);
    files.insert_asset_text("Scenes/Props/stall.scn.ron".as_ref(), stall);
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("tilted", "tilted.scn.ron")
        .unwrap();
    let parent = Placement {
        translation: Vec3::new(7., -2., 5.),
        rotation_degrees: Vec3::new(40., 17., -65.),
        scale: Vec3::new(3., 1., 2.),
    };
    let root = spawn(&mut app, "tilted", parent);
    let id = SceneInstance::find(app.world(), root, "stall/counter").unwrap();
    let expected = parent.transform().to_matrix() * local.transform().to_matrix();
    let actual = app.world().get::<ScenePose>(id).unwrap().0;
    assert!(actual.to_matrix().abs_diff_eq(expected, 1e-5));
    assert!(
        app.world()
            .get::<GlobalTransform>(id)
            .unwrap()
            .to_matrix()
            .abs_diff_eq(expected, 1e-5)
    );
    let vendor = SceneInstance::find(app.world(), root, "stall/vendor").unwrap();
    assert!(
        app.world()
            .get::<ScenePose>(vendor)
            .unwrap()
            .0
            .translation()
            .abs_diff_eq(expected.transform_point3(Vec3::new(0., 0., -1.8)), 1e-5)
    );
    assert_eq!(save(&app, root), source);
}

#[test]
fn scene_with_multiple_spawns_selects_clear_candidate_at_session_start() {
    let mut app = market();
    let root = spawn(&mut app, "props.stall", Placement::default());
    let a = app
        .world_mut()
        .spawn((
            ChildOf(root),
            PlayerSpawn,
            LocalId("blocked".into()),
            ScenePose(GlobalTransform::IDENTITY),
        ))
        .id();
    let b = app
        .world_mut()
        .spawn((
            ChildOf(root),
            PlayerSpawn,
            LocalId("clear".into()),
            ScenePose(GlobalTransform::from_translation(Vec3::X * 10.)),
        ))
        .id();
    assert_eq!(select_scene_spawn(app.world_mut(), root, 0.85).unwrap(), b);
    app.world_mut().entity_mut(b).despawn();
    assert!(select_scene_spawn(app.world_mut(), root, 0.85).is_err());
    assert!(app.world().get_entity(a).is_ok());
}

#[test]
fn elevated_scene_can_spawn_over_a_character_and_preserves_its_local_solid() {
    let mut app = market();
    app.world_mut().spawn((Character, Position(Vec3::ZERO)));
    let root = spawn(
        &mut app,
        "props.stall",
        Placement {
            translation: Vec3::Y * 4.,
            ..default()
        },
    );
    let id = SceneInstance::find(app.world(), root, "counter").unwrap();
    let entity = app.world().entity(id);
    assert_eq!(entity.get::<Position>().unwrap().0, Vec3::Y * 4.);
    let local = entity.get::<SolidBox>().unwrap();
    let obstacle = entity.get::<AreaCollider>().unwrap().bounds_box();
    assert_eq!(obstacle.center, Vec3::Y * 4. + local.offset);
    assert_eq!(obstacle.bounds(), local.half_size);
}

#[test]
fn scene_with_multiple_spawns_can_be_linked_and_loaded_as_root() {
    let (mut app, files) = memory_app();
    let (mut child, meta) = document("child");
    let first = child
        .spawn((LocalId("one".into()), Placement::default(), PlayerSpawn))
        .id();
    let second = child
        .spawn((
            LocalId("two".into()),
            Placement {
                translation: Vec3::Y * 3.,
                ..default()
            },
            PlayerSpawn,
        ))
        .id();
    let text = app
        .world()
        .resource::<SceneSchema>()
        .serialize(&child, [meta, first, second])
        .unwrap();
    files.insert_asset_text("child.scn.ron".as_ref(), &text);
    let (mut parent, info) = document("parent");
    let link = parent
        .spawn((
            LocalId("link".into()),
            Placement {
                translation: Vec3::new(3., 4., 5.),
                rotation_degrees: Vec3::new(20., 30., 40.),
                scale: Vec3::new(1., 2., 3.),
            },
            SceneRef {
                key: "child".into(),
            },
        ))
        .id();
    let text = app
        .world()
        .resource::<SceneSchema>()
        .serialize(&parent, [info, link])
        .unwrap();
    files.insert_asset_text("parent.scn.ron".as_ref(), &text);
    for key in ["child", "parent"] {
        app.world_mut()
            .resource_mut::<SceneCatalog>()
            .register(key, &format!("{key}.scn.ron"))
            .unwrap();
    }
    let root = spawn(&mut app, "parent", Placement::default());
    assert!(SceneInstance::find(app.world(), root, "link/one").is_some());
    let elevated = SceneInstance::find(app.world(), root, "link/two").unwrap();
    let expected = app
        .world()
        .get::<Placement>(SceneInstance::find(app.world(), root, "link").unwrap())
        .unwrap()
        .transform()
        .transform_point(Vec3::Y * 3.);
    assert!(
        app.world()
            .get::<ScenePose>(elevated)
            .unwrap()
            .0
            .translation()
            .abs_diff_eq(expected, 1e-5)
    );
    let other = spawn(&mut app, "child", Placement::default());
    assert!(SceneInstance::find(app.world(), other, "one").is_some());
}

#[test]
fn market_root_loads_scene_owned_gameplay_data_and_selects_spawn() {
    let mut app = market();
    let root = spawn(&mut app, "locations.market", Placement::default());
    let spawn_id = select_scene_spawn(app.world_mut(), root, 0.85).unwrap();
    assert_eq!(
        app.world()
            .get::<ScenePose>(spawn_id)
            .unwrap()
            .0
            .translation(),
        Vec3::new(0., 0., 1.)
    );
    let mut colliders = app.world_mut().query::<&AreaCollider>();
    assert!(colliders.iter(app.world()).count() >= 30);
    assert!(colliders.iter(app.world()).any(|collider| {
        let collider = collider.bounds_box();
        collider
            .center
            .abs_diff_eq(Vec3::new(-6.4, 0.55, -4.6), 1e-5)
            && collider
                .bounds()
                .abs_diff_eq(Vec3::new(1.2, 0.55, 0.7), 1e-5)
    }));
    let mut landings = app.world_mut().query::<&WorldLanding>();
    let landing = landings.iter(app.world()).next().unwrap();
    assert!((landing.height_at(Vec3::new(0., 0., -4.5)).unwrap() - 0.45).abs() < 0.0001);
    let mut conversations = app.world_mut().query::<(&Position, &Interactable)>();
    let interaction = nearest_interaction(
        Vec3::new(3., 0., 3.),
        conversations.iter(app.world()).map(|(p, v)| (p.0, v)),
    )
    .unwrap();
    assert!(matches!(interaction,GameInteraction::Dialogue{speaker:Some(s),..} if s=="Mara"));
    app.world_mut().entity_mut(root).despawn();
    assert_eq!(colliders.iter(app.world()).count(), 0);
    assert_eq!(landings.iter(app.world()).count(), 0);
    assert_eq!(conversations.iter(app.world()).count(), 0);
}

#[test]
fn client_and_server_instantiate_same_scene_with_distinct_runtime_components() {
    let mut app = market();
    let server = spawn(&mut app, "locations.market", Placement::default());
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::for_client(
            "locations.market",
            Placement::default(),
        ))
        .id();
    wait(&mut app, ticket).unwrap();
    for path in [
        "stalls/northwest-stall/market-stall",
        "landing/performance-landing/performance-landing",
        "interactions/mara/mara",
        "shop-entrances/northwest-shop-entrance/shop-entrance",
        "ground/market-grass/market-grass",
        "ground/market-roads/market-roads",
        "ground/market-sidewalks/market-sidewalks",
        "ground/market-paving/market-paving",
        "ground/market-markings/market-markings",
        "ground/perimeter/north",
    ] {
        let a = SceneInstance::find(app.world(), server, path).unwrap();
        let b = SceneInstance::find(app.world(), ticket, path).unwrap();
        assert_eq!(
            app.world().get::<VisualKey>(a).unwrap().0,
            app.world().get::<VisualKey>(b).unwrap().0
        );
        assert!(
            app.world()
                .get::<ScenePose>(a)
                .unwrap()
                .0
                .to_matrix()
                .abs_diff_eq(app.world().get::<ScenePose>(b).unwrap().0.to_matrix(), 1e-5)
        );
        assert!(app.world().get::<AreaCollider>(b).is_none());
        assert!(app.world().get::<WorldLanding>(b).is_none());
        assert!(app.world().get::<Interactable>(b).is_none());
    }
    let stall =
        SceneInstance::find(app.world(), server, "stalls/northwest-stall/market-stall").unwrap();
    assert!(app.world().get::<AreaCollider>(stall).is_some());
    let landing = SceneInstance::find(
        app.world(),
        server,
        "landing/performance-landing/performance-landing",
    )
    .unwrap();
    assert!(app.world().get::<WorldLanding>(landing).is_some());
    let resident = SceneInstance::find(app.world(), server, "interactions/mara/mara").unwrap();
    assert!(app.world().get::<Interactable>(resident).is_some());
    assert_eq!(save(&app, ticket), save(&app, server));
    app.world_mut().entity_mut(ticket).despawn();
    assert!(app.world().get_entity(stall).is_ok());
}

#[test]
fn editing_a_nested_placement_moves_both_client_and_server_instances() {
    let (mut app, files) = memory_app();
    fn add(files: &Dir, base: &Path, dir: &Path) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                add(files, base, &path);
            } else {
                let mut text = fs::read_to_string(&path).unwrap();
                if path.ends_with("Locations/Market/stalls.scn.ron") {
                    let original = "translation: (-6.4, 0.55, -4.6)";
                    assert!(text.contains(original));
                    text = text.replace(original, "translation: (-10.0, 2.0, -4.6)");
                }
                let asset = format!(
                    "Scenes/{}",
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/")
                );
                files.insert_asset_text(asset.as_str().as_ref(), &text);
            }
        }
    }
    let base = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/Scenes"));
    add(&files, base, base);
    let server = spawn(&mut app, "locations.market", Placement::default());
    let client = app
        .world_mut()
        .spawn(SceneRequest::for_client(
            "locations.market",
            Placement::default(),
        ))
        .id();
    wait(&mut app, client).unwrap();
    let path = "stalls/northwest-stall/market-stall";
    let server_item = SceneInstance::find(app.world(), server, path).unwrap();
    let client_item = SceneInstance::find(app.world(), client, path).unwrap();
    let expected = Vec3::new(-10., 2., -4.6);
    assert!(
        app.world()
            .get::<ScenePose>(client_item)
            .unwrap()
            .0
            .translation()
            .abs_diff_eq(expected, 1e-5)
    );
    assert!(
        app.world()
            .get::<AreaCollider>(server_item)
            .unwrap()
            .bounds_box()
            .center
            .abs_diff_eq(expected, 1e-5)
    );
}

#[test]
fn landing_supports_translated_and_rotated_scene_instances() {
    let landing = WorldLanding {
        landing: RaisedLanding {
            half_width: 2.6,
            back_z: -9.,
            platform_front_z: -6.,
            ramp_end_z: -3.,
            height: 0.9,
        },
        pose: GlobalTransform::from(
            Transform::from_xyz(7., 2., 4.).with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
        ),
    };
    let world = landing.pose.transform_point(Vec3::new(0., 0., -4.5));
    assert!((landing.height_at(world).unwrap() - 2.45).abs() < 1e-5);
}

#[test]
fn scene_instantiation_applies_the_parent_transform_to_landing() {
    let mut app = market();
    let root = spawn(
        &mut app,
        "locations.market",
        Placement {
            translation: Vec3::new(7., 2., 4.),
            rotation_degrees: Vec3::new(0., 90., 0.),
            ..default()
        },
    );
    let terrain = SceneInstance::find(
        app.world(),
        root,
        "landing/performance-landing/performance-landing",
    )
    .unwrap();
    let landing = app.world().get::<WorldLanding>(terrain).unwrap();
    let position = landing.pose.transform_point(Vec3::new(0., 0., -4.5));
    assert!((landing.height_at(position).unwrap() - 2.45).abs() < 1e-5);
}

#[test]
fn malformed_scene_gameplay_components_are_rejected() {
    let landing = include_str!("../../fixtures/Scenes/Interactables/performance-landing.scn.ron");
    let dialogue = include_str!("../../fixtures/Scenes/Characters/mara.scn.ron");
    for (source, from, to, expected) in [
        (landing, "half_width: 2.6", "half_width: -2.6", "landing"),
        (dialogue, "range: 2.5", "range: 0.0", "dialogue"),
    ] {
        assert!(source.contains(from));
        let (app, _) = memory_app();
        let schema = app.world().resource::<SceneSchema>();
        let server = app.world().resource::<AssetServer>();
        let result = schema.deserialize(server, &source.replace(from, to), "bad");
        assert!(result.err().unwrap().to_string().contains(expected));
    }
}
