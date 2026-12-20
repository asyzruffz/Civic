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
use civic_game::{AreaObstacle, Character, MoveIntent, MovementPlugin, Position, scene::*};
use std::time::{Duration, Instant};

const ASSETS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets");

fn market() -> App {
    let mut app = App::new();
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
        std::thread::sleep(Duration::from_millis(1));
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
fn linked_copies_share_assets_but_own_their_entities_and_collision() {
    let mut app = market();
    let root = spawn(
        &mut app,
        "market.row",
        Placement {
            x: 1.0,
            z: 2.0,
            quarter_turns: 1,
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
    let shape = app.world().get::<AreaObstacle>(left).unwrap();
    assert_eq!(shape.center, Vec2::new(1., 8.4));
    assert_eq!(shape.half_size, Vec2::new(0.7, 1.2));
    assert_eq!(
        app.world().get::<Position>(right).unwrap().0,
        Vec2::new(1., -4.4)
    );
    assert_eq!(
        app.world()
            .get::<ScenePose>(find("west/vendor"))
            .unwrap()
            .0
            .position(),
        Vec2::new(1.0 - 1.8, 8.4)
    );
    assert_eq!(
        save(&app, root),
        include_str!("../../../Assets/Scenes/Market/row.scn.ron")
            .replace("\r\n", "\n")
            .trim_end()
    );
    assert_eq!(
        save(&app, west),
        include_str!("../../../Assets/Scenes/Market/stall.scn.ron")
            .replace("\r\n", "\n")
            .trim_end()
    );

    let player = app
        .world_mut()
        .spawn((
            Character,
            Position(Vec2::new(-4., 8.4)),
            MoveIntent(Vec2::X),
        ))
        .id();
    app.world_mut()
        .resource_mut::<Time<Fixed>>()
        .advance_by(Duration::from_secs(2));
    app.world_mut().run_schedule(FixedUpdate);
    assert!((app.world().get::<Position>(player).unwrap().0.x + 0.55).abs() < 0.001);
    app.world_mut().entity_mut(west).despawn();
    app.world_mut().run_schedule(FixedUpdate);
    assert!(app.world().get::<Position>(player).unwrap().0.x > 1.);
    assert!(app.world().get_entity(left).is_err());
    assert!(app.world().get::<AreaObstacle>(right).is_some());
    app.world_mut().entity_mut(root).despawn();
    assert!(app.world().get_entity(right).is_err());
}

#[test]
fn overlapping_request_leaves_existing_world_intact() {
    let mut app = market();
    let player = app
        .world_mut()
        .spawn((Character, Position(Vec2::new(6.4, 0.))))
        .id();
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::new("market.row", Placement::default()))
        .id();
    let error = wait(&mut app, ticket).unwrap_err();
    assert!(error.reason.contains("overlaps"));
    assert!(app.world().get_entity(player).is_ok());
    assert!(app.world().get::<Children>(ticket).is_none());
    assert_eq!(
        app.world_mut()
            .query::<&LocalId>()
            .iter(app.world())
            .count(),
        0
    );
}

#[test]
fn cancelled_request_cannot_spawn_later() {
    let mut app = market();
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::new("market.stall", Placement::default()))
        .id();
    app.update();
    app.world_mut().entity_mut(ticket).despawn();
    let second = spawn(&mut app, "market.stall", Placement::default());
    assert!(app.world().get::<SceneInstance>(second).is_some());
    assert_eq!(
        app.world_mut()
            .query::<&AreaObstacle>()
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
        "market.stall",
        Placement {
            x: 3.,
            z: 2.,
            quarter_turns: 1,
        },
    );
    let socket = SceneInstance::find(app.world(), root, "vendor").unwrap();
    let attach = |app: &mut App| {
        app.world_mut()
            .spawn((
                ChildOf(socket),
                SceneRequest::new(
                    "market.stall",
                    Placement {
                        x: 0.,
                        z: -5.,
                        quarter_turns: 3,
                    },
                ),
            ))
            .id()
    };
    let first = attach(&mut app);
    wait(&mut app, first).unwrap();
    let child = SceneInstance::find(app.world(), first, "counter").unwrap();
    let pose = app.world().get::<ScenePose>(child).unwrap().0;
    assert_eq!(
        pose,
        Placement {
            x: -3.8,
            z: 2.,
            quarter_turns: 0
        }
    );
    let duplicate = attach(&mut app);
    assert!(
        wait(&mut app, duplicate)
            .unwrap_err()
            .reason
            .contains("occupied")
    );
    let id = app.world().get::<SceneInstance>(root).unwrap().handle.id();
    app.world_mut().entity_mut(root).despawn();
    assert!(app.world().get_entity(child).is_err());
    for _ in 0..5 {
        app.update();
    }
    assert!(!app.world().resource::<Assets<DynamicWorld>>().contains(id));
}

fn memory_app() -> (App, Dir) {
    let files = Dir::default();
    let root = files.clone();
    let mut app = App::new();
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
            kind: SceneKind::Micro,
        })
        .id();
    (world, id)
}

#[test]
fn authored_district_composes_nested_poses_without_serializing_runtime_state() {
    let (mut app, files) = memory_app();
    let (mut district, metadata) = document("test");
    district.get_mut::<SceneInfo>(metadata).unwrap().kind = SceneKind::District {
        half_size: Vec2::splat(20.),
    };
    let arrival = district
        .spawn((
            LocalId("arrival".into()),
            PlayerSpawn,
            Placement::default(),
            Position(Vec2::ONE),
        ))
        .id();
    let row = district
        .spawn((
            LocalId("row".into()),
            Placement {
                x: 3.,
                z: 0.,
                quarter_turns: 1,
            },
            SceneRef {
                key: "market.row".into(),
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
        "Scenes/Market/row.scn.ron".as_ref(),
        include_str!("../../../Assets/Scenes/Market/row.scn.ron"),
    );
    files.insert_asset_text(
        "Scenes/Market/stall.scn.ron".as_ref(),
        include_str!("../../../Assets/Scenes/Market/stall.scn.ron"),
    );
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("test", "district.scn.ron")
        .unwrap();
    let root = spawn(
        &mut app,
        "test",
        Placement {
            x: 1.,
            z: 2.,
            quarter_turns: 1,
        },
    );
    let counter = SceneInstance::find(app.world(), root, "row/west/counter").unwrap();
    let pose = app.world().get::<ScenePose>(counter).unwrap().0;
    assert_eq!(
        pose,
        Placement {
            x: 7.4,
            z: -1.,
            quarter_turns: 2
        }
    );
    assert_eq!(save(&app, root), source);
}

#[test]
fn cycles_and_unresolved_references_fail_without_spawning_siblings() {
    let row = include_str!("../../../Assets/Scenes/Market/row.scn.ron");
    for (key, reason) in [
        ("market.row", "cycle"),
        ("unknown", "unknown scene"),
        ("market.stall", "stall.scn.ron"),
    ] {
        let (mut app, files) = memory_app();
        files.insert_asset_text(
            "Scenes/Market/row.scn.ron".as_ref(),
            &row.replace("market.stall", key),
        );
        let ticket = app
            .world_mut()
            .spawn(SceneRequest::new("market.row", default()))
            .id();
        let error = wait(&mut app, ticket).unwrap_err();
        assert!(error.path.contains("market.row/east"), "{error}");
        assert!(error.reason.contains(reason), "{error}");
        assert!(app.world().get::<Children>(ticket).is_none());
        assert!(app.world().get::<SceneRequest>(ticket).is_none());
    }
}

#[test]
fn invalid_content_is_rejected_at_the_loading_boundary() {
    let stall = include_str!("../../../Assets/Scenes/Market/stall.scn.ron");
    for (from, to, reason) in [
        ("version: 1", "version: 99", "version"),
        ("market.stall", "wrong.key", "declares"),
        ("4294967291", "4294967292", "numeric file key"),
        ("vendor", "counter", "duplicate LocalId"),
        ("quarter_turns: 0", "quarter_turns: 4", "Placement"),
        ("1.2, 0.7", "-1.2, 0.7", "SolidBox"),
        (
            "resources: {}",
            "resources: {\"civic::scene::LocalId\": (\"unexpected\")}",
            "resources",
        ),
    ] {
        let (mut app, files) = memory_app();
        files.insert_asset_text(
            "Scenes/Market/stall.scn.ron".as_ref(),
            &stall.replace(from, to),
        );
        let ticket = app
            .world_mut()
            .spawn(SceneRequest::new("market.stall", default()))
            .id();
        let error = wait(&mut app, ticket).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
        assert!(app.world().get::<SceneInstance>(ticket).is_none());
    }
}
