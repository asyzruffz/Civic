use super::{venue::SessionRoot, *};
use bevy::asset::{
    AssetPlugin,
    io::{
        AssetSourceBuilder, AssetSourceId,
        memory::{Dir, MemoryAssetReader},
    },
};
use civic_game::{
    AreaObstacle, AssetRoot, Character, CivicScenePlugin, GameData, GameDataPlugin, Interactable,
    Interaction as GameInteraction, MovementPlugin, Position, SceneError, SceneGenerated,
    ScenePose, WorldLanding,
};
use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

fn run_scene(text: &str) -> App {
    run_scene_with_overrides(text, None, None)
}

fn run_scene_with_overrides(
    text: &str,
    spawn_group: Option<&str>,
    spawn_part: Option<&str>,
) -> App {
    run_scene_with_stalls(text, spawn_group, spawn_part, None)
}

fn run_scene_with_stalls(
    text: &str,
    spawn_group: Option<&str>,
    spawn_part: Option<&str>,
    stalls_group: Option<&str>,
) -> App {
    let files = Dir::default();
    files.insert_asset_text("Scenes/Locations/market.scn.ron".as_ref(), text);
    files.insert_asset_text(
        "Scenes/Props/stall.scn.ron".as_ref(),
        include_str!("../../../fixtures/Scenes/Props/stall.scn.ron"),
    );
    files.insert_asset_text(
        "Scenes/Locations/Market/row.scn.ron".as_ref(),
        include_str!("../../../fixtures/Scenes/Locations/Market/row.scn.ron"),
    );
    fn add(
        files: &Dir,
        base: &Path,
        dir: &Path,
        spawn_group: Option<&str>,
        spawn_part: Option<&str>,
        stalls_group: Option<&str>,
    ) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                add(files, base, &path, spawn_group, spawn_part, stalls_group);
            } else {
                let name = path.file_name().unwrap().to_string_lossy();
                if path.ends_with("Locations/market.scn.ron") {
                    continue;
                }
                let original = fs::read_to_string(&path).unwrap();
                let content = match name.as_ref() {
                    "spawns.scn.ron" => spawn_group.unwrap_or(&original),
                    "player-spawn.scn.ron" => spawn_part.unwrap_or(&original),
                    "stalls.scn.ron" => stalls_group.unwrap_or(&original),
                    _ => &original,
                };
                let asset = format!(
                    "Scenes/{}",
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/")
                );
                files.insert_asset_text(asset.as_str().as_ref(), content);
            }
        }
    }
    let base = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/Scenes"));
    add(&files, base, base, spawn_group, spawn_part, stalls_group);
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
    .add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        CivicScenePlugin,
        GameDataPlugin,
        MovementPlugin,
        VenuePlugin,
    ));
    app.finish();
    app.cleanup();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if !matches!(
            app.world().resource::<SessionSceneStatus>(),
            SessionSceneStatus::Loading
        ) {
            break;
        }
        assert!(Instant::now() < deadline, "scene startup timed out");
        thread::sleep(Duration::from_millis(1));
    }
    app
}

#[test]
fn scene_startup_selects_spawn_and_activates_world() {
    let mut app = run_scene(include_str!(
        "../../../fixtures/Scenes/Locations/market.scn.ron"
    ));
    assert!(matches!(
        app.world().resource::<SessionSceneStatus>(),
        SessionSceneStatus::Ready
    ));
    let world = app.world_mut();
    let mut player = world.query_filtered::<&Position, With<Character>>();
    assert_eq!(player.single(world).unwrap().0, Vec3::new(0., 0., 1.));
    let mut landings = world.query::<&WorldLanding>();
    assert_eq!(landings.iter(world).count(), 1);
    let mut targets = world.query::<&Interactable>();
    let rules = &world.resource::<GameData>().rules;
    let quests: Vec<_> = targets
        .iter(world)
        .filter_map(|target| match &target.interaction {
            GameInteraction::Quest(key) => Some(key),
            _ => None,
        })
        .collect();
    assert_eq!(quests.len(), rules.contacts.len() + rules.sites.len());
    for key in rules
        .contacts
        .iter()
        .map(|c| &c.key)
        .chain(rules.sites.iter().map(|s| &s.key))
    {
        assert!(quests.contains(&key));
    }
    assert_eq!(
        targets
            .iter(world)
            .filter(|target| matches!(target.interaction, GameInteraction::Dialogue { .. }))
            .count(),
        1
    );
    assert_eq!(
        targets
            .iter(world)
            .filter(|t| matches!(t.interaction, GameInteraction::CareerBoard))
            .count(),
        1
    );
}

#[test]
fn startup_instantiates_saved_generator_recipe_before_selecting_spawn() {
    use civic_game::{Placement, SceneInstance, SceneRequest};
    let root = include_str!("../../../fixtures/Scenes/Locations/market.scn.ron")
        .replace(
            "entities: {",
            r#"entities: {
                900: (components: {
                    "civic::scene::LocalId": ("event-pitch"),
                    "civic::scene::Placement": (
                        translation: (0.0, 0.0, 28.0),
                        rotation_degrees: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    ),
                }),"#,
        )
        .replace(
            r#""civic::scene::SceneInfo": ("#,
            r#""civic::scene::SceneGenerator": (
                    seed: 7,
                    pitches: [(id: "event-pitch", pinned: Some("props.stall"), enabled: true)],
                    candidates: [(key: "props.stall", weight: 1)],
                ),
                "civic::scene::SceneInfo": ("#,
        );
    let mut app = run_scene(&root);
    assert!(matches!(
        app.world().resource::<SessionSceneStatus>(),
        SessionSceneStatus::Ready
    ));
    assert_eq!(
        app.world().resource::<SceneGenerated>().0["locations.market"]
            .placements
            .len(),
        1
    );
    assert!(
        app.world_mut()
            .query::<&AreaObstacle>()
            .iter(app.world())
            .any(|solid| solid.center.abs_diff_eq(Vec3::new(0., 0.525, 28.), 1e-4))
    );
    let server_root = app
        .world_mut()
        .query_filtered::<Entity, With<SessionRoot>>()
        .single(app.world())
        .unwrap();
    let expected = SceneInstance::generated(app.world(), server_root);
    assert_eq!(expected.len(), 1);
    let client = app
        .world_mut()
        .spawn(SceneRequest::for_client(
            "locations.market",
            Placement::default(),
        ))
        .id();
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.world().get::<SceneInstance>(client).is_none() {
        app.update();
        assert!(app.world().get::<SceneError>(client).is_none());
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(SceneInstance::generated(app.world(), client), expected);
    let child = SceneInstance::find(app.world(), client, "generated-event-pitch/counter").unwrap();
    assert!(app.world().get::<AreaObstacle>(child).is_none());
}

#[test]
fn linked_and_runtime_loaded_scenes_expand_their_own_recipes() {
    use civic_game::{Placement, SceneInstance, SceneRequest};
    let group = include_str!("../../../fixtures/Scenes/Locations/Market/stalls.scn.ron")
        .replace(
            "entities: {",
            r#"entities: {
                900: (components: {
                    "civic::scene::LocalId": ("event-pitch"),
                    "civic::scene::Placement": (
                        translation: (0.0, 0.0, 28.0),
                        rotation_degrees: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    ),
                }),"#,
        )
        .replace(
            r#""civic::scene::SceneInfo": ("#,
            r#""civic::scene::SceneGenerator": (
                    seed: 7,
                    pitches: [(id: "event-pitch", pinned: Some("props.stall"), enabled: true)],
                    candidates: [(key: "props.stall", weight: 1)],
                ),
                "civic::scene::SceneInfo": ("#,
        );
    let mut app = run_scene_with_stalls(
        include_str!("../../../fixtures/Scenes/Locations/market.scn.ron"),
        None,
        None,
        Some(&group),
    );
    assert!(matches!(
        app.world().resource::<SessionSceneStatus>(),
        SessionSceneStatus::Ready
    ));
    let root = app
        .world_mut()
        .query_filtered::<Entity, With<SessionRoot>>()
        .single(app.world())
        .unwrap();
    assert!(
        SceneInstance::find(app.world(), root, "stalls/generated-event-pitch/counter").is_some()
    );
    let dynamic = app
        .world_mut()
        .spawn(SceneRequest::new(
            "locations.market.stalls",
            Placement {
                translation: Vec3::new(0., 0., -60.),
                rotation_degrees: Vec3::new(0., 90., 0.),
                scale: Vec3::new(2., 1., 3.),
            },
        ))
        .id();
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.world().get::<SceneInstance>(dynamic).is_none() {
        app.update();
        assert!(app.world().get::<SceneError>(dynamic).is_none());
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    let counter =
        SceneInstance::find(app.world(), dynamic, "generated-event-pitch/counter").unwrap();
    assert!(app.world().get::<AreaObstacle>(counter).is_some());
    assert!(
        app.world()
            .get::<ScenePose>(counter)
            .unwrap()
            .0
            .translation()
            .abs_diff_eq(Vec3::new(84., 0., -60.), 1e-4)
    );
}

#[test]
fn startup_uses_the_position_authored_in_the_scene() {
    let group = include_str!("../../../fixtures/Scenes/Locations/Market/spawns.scn.ron").replace(
        "translation: (0.0, 0.0, 1.0)",
        "translation: (0.0, 0.0, -1.0)",
    );
    let mut app = run_scene_with_overrides(
        include_str!("../../../fixtures/Scenes/Locations/market.scn.ron"),
        Some(&group),
        None,
    );
    assert!(matches!(
        app.world().resource::<SessionSceneStatus>(),
        SessionSceneStatus::Ready
    ));
    let world = app.world_mut();
    let mut player = world.query_filtered::<&Position, With<Character>>();
    assert_eq!(player.single(world).unwrap().0, Vec3::new(0., 0., -1.));
}

#[test]
fn startup_fails_when_scene_has_no_spawn() {
    let source = include_str!("../../../fixtures/Scenes/Spawns/player-spawn.scn.ron")
        .replace("\"civic::scene::PlayerSpawn\": (),", "");
    let mut app = run_scene_with_overrides(
        include_str!("../../../fixtures/Scenes/Locations/market.scn.ron"),
        None,
        Some(&source),
    );
    assert!(
        matches!(app.world().resource::<SessionSceneStatus>(),SessionSceneStatus::Failed(error) if error.contains("spawn"))
    );
    let world = app.world_mut();
    let mut players = world.query::<&Character>();
    assert_eq!(players.iter(world).count(), 0);
}

#[test]
fn malformed_root_fails_before_a_player_is_created() {
    let mut app = run_scene("(invalid");
    assert!(matches!(
        app.world().resource::<SessionSceneStatus>(),
        SessionSceneStatus::Failed(_)
    ));
    let world = app.world_mut();
    let mut players = world.query::<&Character>();
    assert_eq!(players.iter(world).count(), 0);
}

#[test]
fn live_scene_changes_keep_old_instance_until_replacement_succeeds() {
    use civic_game::{AreaObstacle, Placement};
    let mut app = run_scene(include_str!(
        "../../../fixtures/Scenes/Locations/market.scn.ron"
    ));
    let pose = Placement {
        translation: Vec3::new(0., 0., 28.),
        ..default()
    };
    let id = app
        .world_mut()
        .resource_mut::<SceneEdits>()
        .place("event-stall", "props.stall", pose);
    let wait = |app: &mut App, id| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            let status = app
                .world()
                .resource::<SceneEdits>()
                .status(id)
                .unwrap()
                .clone();
            if status != SceneEditStatus::Pending {
                return status;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
    };
    assert_eq!(wait(&mut app, id), SceneEditStatus::Applied);
    let before = app
        .world_mut()
        .query::<&AreaObstacle>()
        .iter(app.world())
        .count();
    let bad =
        app.world_mut()
            .resource_mut::<SceneEdits>()
            .replace("event-stall", "missing.scene", pose);
    assert!(matches!(wait(&mut app, bad), SceneEditStatus::Failed(_)));
    assert_eq!(
        app.world_mut()
            .query::<&AreaObstacle>()
            .iter(app.world())
            .count(),
        before
    );
    let replacement = app.world_mut().resource_mut::<SceneEdits>().replace(
        "event-stall",
        "props.stall",
        Placement {
            translation: Vec3::new(4., 0., 28.),
            ..default()
        },
    );
    assert_eq!(wait(&mut app, replacement), SceneEditStatus::Applied);
    assert_eq!(
        app.world_mut()
            .query::<&AreaObstacle>()
            .iter(app.world())
            .count(),
        before
    );
    let remove = app
        .world_mut()
        .resource_mut::<SceneEdits>()
        .remove("event-stall");
    assert_eq!(wait(&mut app, remove), SceneEditStatus::Applied);
    assert!(
        app.world_mut()
            .query::<&AreaObstacle>()
            .iter(app.world())
            .count()
            < before
    );
}

#[test]
fn live_scene_rejects_obstructed_placements_and_cancels_pending_loads() {
    use civic_game::Placement;
    let mut app = run_scene(include_str!(
        "../../../fixtures/Scenes/Locations/market.scn.ron"
    ));
    let blocked = app.world_mut().resource_mut::<SceneEdits>().place(
        "blocked",
        "props.stall",
        Placement {
            translation: Vec3::new(0., 0., 1.),
            ..default()
        },
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        if !matches!(
            app.world().resource::<SceneEdits>().status(blocked),
            Some(SceneEditStatus::Pending)
        ) {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    assert!(
        matches!(app.world().resource::<SceneEdits>().status(blocked), Some(SceneEditStatus::Failed(error)) if error.contains("obstructed"))
    );
    let target = app.world_mut().resource_mut::<SceneEdits>().place(
        "cancelled",
        "props.stall",
        Placement {
            translation: Vec3::new(0., 0., 28.),
            ..default()
        },
    );
    let cancel = app.world_mut().resource_mut::<SceneEdits>().cancel(target);
    app.update();
    assert_eq!(
        app.world().resource::<SceneEdits>().status(target),
        Some(&SceneEditStatus::Cancelled)
    );
    assert_eq!(
        app.world().resource::<SceneEdits>().status(cancel),
        Some(&SceneEditStatus::Applied)
    );
}

#[test]
fn merebridge_starts_and_all_doors_allow_round_trips() {
    use civic_game::{Doorway, Velocity};
    use civic_protocol::SessionResult;

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let mut app = App::new();
    app.insert_resource(root.clone()).add_plugins((
        MinimalPlugins,
        root.asset_plugin(),
        CivicScenePlugin,
        GameDataPlugin,
        MovementPlugin,
        VenuePlugin,
    ));
    app.finish();
    app.cleanup();
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        app.update();
        match app.world().resource::<SessionSceneStatus>() {
            SessionSceneStatus::Ready => break,
            SessionSceneStatus::Failed(message) => panic!("{message}"),
            SessionSceneStatus::Loading => assert!(Instant::now() < deadline),
        }
        thread::sleep(Duration::from_millis(1));
    }
    let world = app.world_mut();
    let player = world
        .query_filtered::<Entity, With<Character>>()
        .single(world)
        .unwrap();
    assert!(travel(world).is_none());
    verify_city_routes(world, player);
    let doors: Vec<_> = world
        .query::<(&Doorway, &Position)>()
        .iter(world)
        .map(|(d, p)| (d.clone(), p.0))
        .collect();
    assert_eq!(doors.len(), 134);
    for (entry, start) in doors.iter().filter(|(d, _)| !d.exit) {
        let (_, end) = doors
            .iter()
            .find(|(d, _)| d.pair == entry.pair && d.exit)
            .unwrap();
        world
            .entity_mut(player)
            .insert((Position(*start), Velocity(Vec3::X)));
        for expected in [end, start] {
            assert!(
                matches!(travel(world), Some(SessionResult::Travelled)),
                "{}",
                entry.pair
            );
            assert_eq!(
                world.get::<Position>(player).unwrap().0,
                *expected,
                "{}",
                entry.pair
            );
            assert_eq!(world.get::<Velocity>(player).unwrap().0, Vec3::ZERO);
        }
    }
}

/// Exercise actual collision sweeps, including height changes and open spaces
/// between parts of a compound model.
fn verify_city_routes(world: &mut World, player: Entity) {
    use civic_game::{MoveIntent, MovementSettings, Velocity};

    let mut walk = |start: Vec3, end: Vec3| {
        let direction = (end - start).with_y(0.);
        let seconds = direction.length() / world.resource::<MovementSettings>().walk_speed;
        world.entity_mut(player).insert((
            Position(start),
            MoveIntent(direction.normalize()),
            Velocity::default(),
        ));
        let steps = (seconds * 4.).ceil() as u32;
        for _ in 0..steps {
            world
                .resource_mut::<Time<Fixed>>()
                .advance_by(Duration::from_secs_f32(seconds / steps as f32));
            world.run_schedule(FixedUpdate);
        }
        world.get::<Position>(player).unwrap().0
    };
    for (start, end) in [
        (Vec3::new(-13., 0., 0.), Vec3::new(13., 0., 0.)),
        (Vec3::new(-29., 0., -19.), Vec3::new(-29., 0., -26.8)),
        (Vec3::new(134., 0., -27.), Vec3::new(147., 0., -43.)),
        (Vec3::new(147., 3.64, -43.), Vec3::new(157., 0., -53.)),
        (Vec3::new(157., 6.44, -53.), Vec3::new(157., 0., -65.)),
        (Vec3::new(129., 0., 18.), Vec3::new(142., 0., 8.)),
        (Vec3::new(-23., 0., 44.), Vec3::new(-23., 0., 52.)),
    ] {
        let actual = walk(start, end);
        let height = if end.x == -29. {
            0.8
        } else if end.x > 106. {
            ((-30. - end.z) * 0.28).clamp(0., 7.)
        } else {
            0.
        };
        assert!(
            actual.distance(end.with_y(height)) < 0.05,
            "{start} to {end} stopped at {actual}"
        );
    }
    for (start, end, limit) in [
        (Vec3::new(-15., 0., 8.), Vec3::new(0., 0., 8.), -12.84),
        (Vec3::new(129., 0., -2.), Vec3::new(143., 0., -2.), 133.2),
        (Vec3::new(197., 0., 0.), Vec3::new(206., 0., 0.), 199.16),
    ] {
        let actual = walk(start, end);
        assert!(
            actual.x <= limit && actual.x > start.x,
            "boundary at {limit}, position {actual}"
        );
    }
}

mod console {
    use super::super::{SceneEditStatus, SceneEdits, VenuePlugin};
    use crate::console::{ConsoleState, ServerConsolePlugin, execute};
    use bevy::prelude::*;

    #[test]
    fn scene_command_is_owned_by_the_scene_plugin() {
        let mut app = App::new();
        app.add_plugins(ServerConsolePlugin);
        assert!(execute("help", app.world_mut()).contains("debug civic"));
        assert!(execute("scene status 1", app.world_mut()).contains("Unknown command"));

        app.add_plugins(VenuePlugin);
        let world = app.world_mut();
        assert!(execute("help", world).contains("scene <add|replace|remove|cancel|status>"));
        world.resource_mut::<ConsoleState>().debug = false;
        assert!(execute("scene remove sample", world).contains("Debug mode required"));
        assert!(world.resource::<SceneEdits>().status(1).is_none());

        world.resource_mut::<ConsoleState>().debug = true;
        assert_eq!(
            execute("scene add slot key NaN 0 0", world),
            "Expected finite XYZ coordinates."
        );
        assert!(world.resource::<SceneEdits>().status(1).is_none());
        assert_eq!(
            execute("scene add slot key 1 2 3 7", world),
            "Scene edit 1 queued."
        );
        assert_eq!(
            world.resource::<SceneEdits>().status(1),
            Some(&SceneEditStatus::Pending)
        );
        assert!(execute("scene status 1", world).contains("Pending"));
    }

    #[test]
    fn scene_command_registration_survives_console_plugin_added_after_scene() {
        let mut app = App::new();
        app.add_plugins((VenuePlugin, ServerConsolePlugin));
        assert!(
            execute("help", app.world_mut()).contains("scene <add|replace|remove|cancel|status>")
        );
    }
}
