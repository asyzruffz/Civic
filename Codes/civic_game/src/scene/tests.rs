mod capsule_tests {
    use super::super::SolidCapsule;
    use bevy::prelude::*;

    #[test]
    fn capsule_follows_rotation_and_uniform_scale() {
        let shape = SolidCapsule {
            offset: Vec3::ZERO,
            radius: 0.5,
            half_segment: 1.,
        };
        let pose = GlobalTransform::from(
            Transform::from_xyz(1., 2., 3.)
                .with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(2.)),
        );
        let world = shape.obstacle(pose).unwrap();
        assert!((world.a - Vec3::new(3., 2., 3.)).length() < 1e-5);
        assert!((world.b - Vec3::new(-1., 2., 3.)).length() < 1e-5);
        assert!((world.radius - 1.).abs() < 1e-5);
        assert!(
            shape
                .obstacle(GlobalTransform::from(Transform::from_scale(Vec3::new(
                    1., 2., 1.
                ))))
                .is_none()
        );
    }
}

mod agreement_tests {
    use super::super::agreement::*;
    use super::super::{SceneCatalog, SceneSchema};
    use crate::{
        AreaCollider, AssetRoot, CivicScenePlugin, SceneError, SceneInstance, SceneRequest,
        generate_scenes,
    };
    use bevy::asset::{
        AssetPlugin,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    };
    use bevy::{MinimalPlugins, prelude::*};
    use std::collections::HashMap;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    fn digest(source: &str) -> [u8; 32] {
        let files = Dir::default();
        files.insert_asset_text("stall.scn.ron".as_ref(), source);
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
        .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin))
        .insert_resource(SceneCatalog {
            paths: HashMap::from([("props.stall".into(), "stall.scn.ron".into())]),
            ..default()
        });
        app.finish();
        app.cleanup();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            match app.world().resource::<SceneContent>() {
                SceneContent::Ready(digest) => return *digest,
                SceneContent::Failed(error) => panic!("{error}"),
                SceneContent::Loading => {}
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn digest_ignores_file_keys_and_visual_paths_but_tracks_gameplay() {
        let scene = include_str!("../../../fixtures/Scenes/Props/stall.scn.ron");
        let baseline = digest(scene);
        let visual = scene
            .replace("4294967293", "4294967100")
            .replace("props.counter", "other.counter");
        assert_eq!(digest(&visual), baseline);
        let first = scene.find("\"civic::scene::LocalId\"").unwrap();
        let second = scene[first..].find("\"civic::scene::Placement\"").unwrap() + first;
        let third = scene[second..].find("\"civic::scene::Socket\"").unwrap() + second;
        let reordered = format!(
            "{}{}{}{}",
            &scene[..first],
            &scene[second..third],
            &scene[first..second],
            &scene[third..]
        );
        assert_eq!(digest(&reordered), baseline);
        let gameplay = scene.replace("half_size: (1.1, 0.5, 0.62)", "half_size: (2.1, 0.5, 0.62)");
        assert_ne!(digest(&gameplay), baseline);
    }

    #[test]
    fn generated_scene_can_itself_generate_another_scene() {
        let files = Dir::default();
        let scene = |key: &str, candidate: &str, pitch: &str| {
            format!(
                r#"(
            resources: {{}},
            entities: {{
                4294967293: (components: {{
                    "civic::scene::LocalId": ("{pitch}"),
                    "civic::scene::Placement": (
                        translation: (0.0, 0.0, 0.0),
                        rotation_degrees: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    ),
                }}),
                4294967294: (components: {{
                    "civic::scene::SceneInfo": (key: "{key}", version: 1),
                    "civic::scene::SceneGenerator": (
                        seed: 1,
                        pitches: [(id: "{pitch}", pinned: Some("{candidate}"), enabled: true)],
                        candidates: [(key: "{candidate}", weight: 1)],
                    ),
                }}),
            }},
        )"#
            )
        };
        files.insert_asset_text("a.scn.ron".as_ref(), &scene("gen.a", "gen.b", "a"));
        files.insert_asset_text("b.scn.ron".as_ref(), &scene("gen.b", "props.stall", "b"));
        let varied = scene("gen.c", "gen.b", "c")
            .replace("pinned: Some(\"gen.b\")", "pinned: None")
            .replace(
                "candidates: [(key: \"gen.b\", weight: 1)]",
                "candidates: [(key: \"gen.b\", weight: 1), (key: \"props.stall\", weight: 1)]",
            );
        files.insert_asset_text("c.scn.ron".as_ref(), &varied);
        files.insert_asset_text(
            "stall.scn.ron".as_ref(),
            include_str!("../../../fixtures/Scenes/Props/stall.scn.ron"),
        );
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
        .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin))
        .insert_resource(SceneCatalog {
            paths: HashMap::from([
                ("gen.a".into(), "a.scn.ron".into()),
                ("gen.b".into(), "b.scn.ron".into()),
                ("gen.c".into(), "c.scn.ron".into()),
                ("props.stall".into(), "stall.scn.ron".into()),
            ]),
            ..default()
        });
        app.finish();
        app.cleanup();
        let ticket = app
            .world_mut()
            .spawn(SceneRequest::new("gen.a", Default::default()))
            .id();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            if let Some(error) = app.world().get::<SceneError>(ticket) {
                panic!("{error}");
            }
            if app.world().get::<SceneInstance>(ticket).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        let counter =
            SceneInstance::find(app.world(), ticket, "generated-a/generated-b/counter").unwrap();
        assert!(app.world().get::<AreaCollider>(counter).is_some());
        assert_eq!(SceneInstance::generated(app.world(), ticket).len(), 2);
        let client = app
            .world_mut()
            .spawn(SceneRequest::for_client("gen.a", Default::default()))
            .id();
        loop {
            app.update();
            if let Some(error) = app.world().get::<SceneError>(client) {
                panic!("{error}");
            }
            if app.world().get::<SceneInstance>(client).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(
            SceneInstance::generated(app.world(), ticket),
            SceneInstance::generated(app.world(), client)
        );
        let client_counter =
            SceneInstance::find(app.world(), client, "generated-a/generated-b/counter").unwrap();
        assert!(app.world().get::<AreaCollider>(client_counter).is_none());
        let saved = app
            .world()
            .resource::<SceneSchema>()
            .serialize(
                app.world(),
                app.world().get::<Children>(ticket).unwrap().iter(),
            )
            .unwrap();
        assert!(saved.contains("civic::scene::SceneGenerator"));
        assert!(!saved.contains("generated-a"));
        let mut recipe = app.world().resource::<SceneGenerated>().1["gen.a"].clone();
        recipe.seed = 123;
        let expected = generate_scenes(&recipe).unwrap().placements[0].key.clone();
        let seeded = app
            .world_mut()
            .spawn(SceneRequest::new("gen.a", Default::default()).with_seed(123))
            .id();
        loop {
            app.update();
            if let Some(error) = app.world().get::<SceneError>(seeded) {
                panic!("{error}");
            }
            if app.world().get::<SceneInstance>(seeded).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(SceneInstance::generated(app.world(), seeded)[0].1, expected);
        let mut recipe = app.world().resource::<SceneGenerated>().1["gen.c"].clone();
        let outcomes: Vec<_> = (0..32)
            .map(|seed| {
                recipe.seed = seed;
                (
                    seed,
                    generate_scenes(&recipe).unwrap().placements[0].key.clone(),
                )
            })
            .collect();
        let other = outcomes
            .iter()
            .find(|(_, choice)| choice != &outcomes[0].1)
            .unwrap();
        for (seed, choice) in [&outcomes[0], other] {
            let instance = app
                .world_mut()
                .spawn(SceneRequest::new("gen.c", Default::default()).with_seed(*seed))
                .id();
            loop {
                app.update();
                if let Some(error) = app.world().get::<SceneError>(instance) {
                    panic!("{error}");
                }
                if app.world().get::<SceneInstance>(instance).is_some() {
                    break;
                }
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(1));
            }
            assert_eq!(
                &SceneInstance::generated(app.world(), instance)[0].1,
                choice
            );
        }
        app.world_mut().entity_mut(ticket).despawn();
        assert!(app.world().get_entity(counter).is_err());
        assert!(app.world().get_entity(client_counter).is_ok());
    }
}

mod generation_tests {
    use super::super::definition::{Placement, SolidBox};
    use super::super::generation::*;
    use crate::AreaBox;
    use bevy::prelude::*;

    fn recipe() -> SceneRecipe {
        SceneRecipe {
            id: "market-pitches".into(),
            seed: 42,
            pitches: (0..4)
                .map(|i| ScenePitch {
                    id: format!("pitch-{i}"),
                    placement: Placement {
                        translation: Vec3::new(i as f32 * 4., 0., 0.),
                        ..default()
                    },
                    required: false,
                    pinned: None,
                })
                .collect(),
            candidates: ["props.stall", "locations.market.row"]
                .into_iter()
                .map(|key| SceneCandidate {
                    key: key.into(),
                    weight: 1,
                    footprint: SolidBox {
                        offset: Vec3::ZERO,
                        half_size: Vec3::ONE,
                    },
                })
                .collect(),
            reserved: vec![],
        }
    }

    #[test]
    fn stable_under_reordering_and_preserves_pins() {
        let mut input = recipe();
        let expected = generate_scenes(&input).unwrap().placements;
        assert_eq!(
            expected
                .iter()
                .map(|item| item.key.as_str())
                .collect::<Vec<_>>(),
            [
                "props.stall",
                "props.stall",
                "locations.market.row",
                "locations.market.row"
            ]
        );
        input.pitches.reverse();
        input.candidates.reverse();
        assert_eq!(expected, generate_scenes(&input).unwrap().placements);
        input.pitches[0].pinned = Some("props.stall".into());
        input.seed += 1;
        assert!(
            generate_scenes(&input)
                .unwrap()
                .placements
                .iter()
                .any(|v| v.pitch == "pitch-3" && v.key == "props.stall")
        );
    }

    #[test]
    fn blocked_optional_pitch_reports_and_required_pitch_fails() {
        let mut input = recipe();
        input
            .reserved
            .push(AreaBox::axis_aligned(Vec3::ZERO, Vec3::splat(2.)));
        let result = generate_scenes(&input).unwrap();
        assert_eq!(result.placements.len(), 3);
        assert_eq!(result.diagnostics[0].pitch, "pitch-0");
        input.pitches[0].required = true;
        assert_eq!(generate_scenes(&input).unwrap_err().path, "pitch-0");
    }

    #[test]
    fn rejects_duplicate_pitches_and_missing_pin() {
        let mut input = recipe();
        input.pitches[1].id = input.pitches[0].id.clone();
        assert!(generate_scenes(&input).is_err());
        let mut input = recipe();
        input.pitches[0].pinned = Some("unknown".into());
        assert!(generate_scenes(&input).is_err());
    }
}
