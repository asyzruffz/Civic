mod gizmo_tests {
    use super::super::gizmo::*;
    use bevy::prelude::*;

    #[test]
    fn pick_and_drag_all_nine_handles() {
        let camera = Quat::from_euler(EulerRot::YXZ, 0.48, -0.52, 0.);
        let project = |v: Vec3| (camera.inverse() * v).xy() * Vec2::new(1., -1.) * SIZE;
        for (i, axis) in AXES.into_iter().enumerate() {
            let start = project(axis);
            for tool in [Tool::Move, Tool::Scale] {
                let h = pick(default(), tool, Vec2::ZERO, start, camera, 1. / SIZE).unwrap();
                let p = h.drag(default(), start, 2. * start, false);
                assert_eq!(h.axis, i);
                if tool == Tool::Move {
                    assert!(p.translation.abs_diff_eq(axis, 1e-4));
                } else {
                    assert!(p.scale.abs_diff_eq(Vec3::ONE + axis, 1e-4));
                }
            }
            let start = project(ring(i, 0.67));
            let end = project(ring(i, 1.17));
            let h = pick(
                default(),
                Tool::Rotate,
                Vec2::ZERO,
                start,
                camera,
                1. / SIZE,
            )
            .unwrap();
            assert_eq!(h.axis, i);
            let pose = h.drag(default(), start, end, false);
            assert!(
                pose.transform()
                    .rotation
                    .abs_diff_eq(Quat::from_axis_angle(axis, 0.5), 1e-4)
            );
        }
    }
}

use crate::{
    document::{Codec, Library},
    generation::bake,
    generation::candidate,
    generation::capture,
    generation::persist,
    generation::pin,
    generation::preview,
    inspector::{Edit, Field},
    project::load_documents,
    project::set_startup,
    viewport::GeneratedPreview,
    viewport::View,
    viewport::sync,
};
use bevy::{asset::AssetPlugin, input_focus::InputFocus, prelude::*, window::WindowCloseRequested};
use civic_client::VisualCatalog;
use civic_game::{
    AreaCollider, AssetRoot, CivicScenePlugin, LocalId, Placement, PlayerSpawn, SceneDialogue,
    SceneError, SceneInstance, SceneLanding, ScenePose, SceneRef, SceneRequest, SceneSchemaPlugin,
    SolidBox, SolidCapsule, SolidSphere, VisualKey,
};
use std::{
    env,
    f32::consts::FRAC_PI_2,
    fs,
    path::Path,
    path::PathBuf,
    process,
    sync::atomic::{AtomicU32, Ordering},
    thread,
    time::{Duration, Instant},
};

const ROW: &str = include_str!("../../fixtures/Scenes/Locations/Market/row.scn.ron");
const STALL: &str = include_str!("../../fixtures/Scenes/Props/stall.scn.ron");

#[test]
fn nested_generator_preview_matches_runtime_and_baked_scene() {
    use civic_game::{GeneratorCandidate, GeneratorPitch, LocalId, SceneGenerator};
    let f = Fixture::new();
    let mut lib = f.load();
    let child_path = f.row().with_file_name("generator.cluster.scn.ron");
    lib.create(&f.codec(), &child_path).unwrap();
    lib.edit(&f.codec(), |doc, _| {
        let pitch = doc
            .world
            .spawn((LocalId("cluster-pitch".into()), Placement::default()))
            .id();
        doc.entities.push(pitch);
        doc.world.entity_mut(doc.metadata).insert(SceneGenerator {
            seed: 19,
            pitches: vec![GeneratorPitch {
                id: "cluster-pitch".into(),
                pinned: Some("props.stall".into()),
                enabled: true,
            }],
            candidates: vec![GeneratorCandidate {
                key: "props.stall".into(),
                weight: 1,
            }],
        });
        Ok(())
    })
    .unwrap();
    lib.save(&f.codec()).unwrap();

    let root_path = f.row().with_file_name("generator.market.scn.ron");
    lib.create(&f.codec(), &root_path).unwrap();
    lib.edit(&f.codec(), |doc, _| {
        for (name, x) in [
            ("west-pitch", -5.),
            ("east-pitch", 5.),
            ("blocked-pitch", 0.),
        ] {
            let pitch = doc
                .world
                .spawn((
                    LocalId(name.into()),
                    Placement {
                        translation: Vec3::new(x, 0., 0.),
                        ..default()
                    },
                ))
                .id();
            doc.entities.push(pitch);
        }
        let obstacle = doc
            .world
            .spawn((
                LocalId("reserved-space".into()),
                Placement::default(),
                SolidBox {
                    offset: Vec3::new(0., 0.525, 0.),
                    half_size: Vec3::ONE,
                },
            ))
            .id();
        doc.entities.push(obstacle);
        Ok(())
    })
    .unwrap();
    lib.extraction_selection.extend([
        "west-pitch".into(),
        "east-pitch".into(),
        "blocked-pitch".into(),
    ]);
    capture(&mut lib).unwrap();
    candidate(&mut lib, "generator.cluster").unwrap();
    candidate(&mut lib, "props.stall").unwrap();
    preview(&mut lib, &f.codec(), false).unwrap();
    for _ in 0..32 {
        if lib
            .generator
            .preview
            .iter()
            .any(|item| item.key == "generator.cluster")
        {
            break;
        }
        preview(&mut lib, &f.codec(), true).unwrap();
    }
    let pinned = lib
        .generator
        .preview
        .iter()
        .find(|item| item.key == "generator.cluster")
        .unwrap()
        .pitch
        .clone();
    lib.selected = pinned.clone();
    pin(&mut lib).unwrap();
    preview(&mut lib, &f.codec(), true).unwrap();
    assert!(
        lib.generator
            .preview
            .iter()
            .any(|item| item.pitch == pinned && item.key == "generator.cluster")
    );
    let expected = lib.generator.preview.clone();
    assert_eq!(expected.len(), 2);
    assert_eq!(lib.generator.diagnostics.len(), 1);
    assert!(lib.generator.diagnostics[0].contains("blocked-pitch"));
    assert_eq!(
        lib.generator.preview_graph["generator.cluster"]
            .placements
            .len(),
        1
    );
    persist(&mut lib, &f.codec()).unwrap();
    lib.save(&f.codec()).unwrap();

    // Supply the default game catalog alongside the two authoring fixtures.
    fn copy_scenes(source: &Path, target: &Path) {
        fs::create_dir_all(target).unwrap();
        for entry in fs::read_dir(source).unwrap() {
            let entry = entry.unwrap();
            if entry.path().is_dir() {
                copy_scenes(&entry.path(), &target.join(entry.file_name()));
            } else {
                fs::copy(entry.path(), target.join(entry.file_name())).unwrap();
            }
        }
    }
    let source = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/Scenes"));
    copy_scenes(source, &f.root.join("Scenes"));
    let mut runtime = App::new();
    runtime.insert_resource(AssetRoot::new(&f.root));
    runtime.add_plugins((
        MinimalPlugins,
        AssetPlugin {
            file_path: f.root.display().to_string(),
            ..default()
        },
        CivicScenePlugin,
    ));
    runtime.finish();
    runtime.cleanup();
    let ticket = runtime
        .world_mut()
        .spawn(SceneRequest::new("generator.market", Placement::default()))
        .id();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        runtime.update();
        if let Some(error) = runtime.world().get::<SceneError>(ticket) {
            panic!("{error}");
        }
        if runtime.world().get::<SceneInstance>(ticket).is_some() {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    for item in &expected {
        let path = if item.key == "generator.cluster" {
            format!("generated-{}/generated-cluster-pitch/counter", item.pitch)
        } else {
            format!("generated-{}/counter", item.pitch)
        };
        let entity = SceneInstance::find(runtime.world(), ticket, &path).unwrap();
        assert!(runtime.world().get::<AreaCollider>(entity).is_some());
        assert!(
            runtime
                .world()
                .get::<ScenePose>(entity)
                .unwrap()
                .0
                .translation()
                .abs_diff_eq(item.placement.translation, 1e-5)
        );
    }
    preview(&mut lib, &f.codec(), true).unwrap();
    let rerolled = lib.generator.preview.clone();
    assert!(
        rerolled
            .iter()
            .any(|item| item.pitch == pinned && item.key == "generator.cluster")
    );
    let seeded = runtime
        .world_mut()
        .spawn(
            SceneRequest::new("generator.market", Placement::default())
                .with_seed(lib.generator.seed),
        )
        .id();
    loop {
        runtime.update();
        if let Some(error) = runtime.world().get::<SceneError>(seeded) {
            panic!("{error}");
        }
        if runtime.world().get::<SceneInstance>(seeded).is_some() {
            break;
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    }
    let actual = SceneInstance::generated(runtime.world(), seeded);
    for item in &rerolled {
        assert!(actual.iter().any(|(path, key, placement)| path
            == &format!("generated-{}", item.pitch)
            && key == &item.key
            && placement == &item.placement));
    }
    let mut preview = App::new();
    preview
        .add_plugins(MinimalPlugins)
        .init_resource::<View>()
        .insert_resource(lib)
        .add_systems(Update, sync);
    preview.update();
    assert_eq!(
        preview
            .world_mut()
            .query::<&VisualKey>()
            .iter(preview.world())
            .count(),
        4
    );
    let mut lib = preview.world_mut().remove_resource::<Library>().unwrap();
    bake(&mut lib, &f.codec()).unwrap();
    lib.save(&f.codec()).unwrap();
    let mut reopened = Library::default();
    reopened.open_path(&f.codec(), &root_path).unwrap();
    let doc = &reopened.files[&reopened.active].doc;
    for item in &rerolled {
        let entity = doc
            .entities
            .iter()
            .copied()
            .find(|entity| {
                doc.world
                    .get::<LocalId>(*entity)
                    .is_some_and(|id| id.0 == format!("generated-{}", item.pitch))
            })
            .unwrap();
        assert_eq!(doc.world.get::<Placement>(entity), Some(&item.placement));
        assert_eq!(doc.world.get::<SceneRef>(entity).unwrap().key, item.key);
    }
    let mut baked = App::new();
    baked
        .add_plugins(MinimalPlugins)
        .init_resource::<View>()
        .insert_resource(reopened)
        .add_systems(Update, sync);
    baked.update();
    assert_eq!(
        baked
            .world_mut()
            .query::<&VisualKey>()
            .iter(baked.world())
            .count(),
        4
    );
}

#[test]
fn generator_validation_rejects_unknown_candidates_without_mutation() {
    use civic_game::{GeneratorCandidate, GeneratorPitch, LocalId, SceneGenerator};
    let f = Fixture::new();
    let mut lib = f.load();
    let before = lib.members.len();
    let error = lib
        .edit(&f.codec(), |doc, _| {
            let pitch = doc
                .world
                .spawn((LocalId("pitch".into()), Placement::default()))
                .id();
            doc.entities.push(pitch);
            doc.world.entity_mut(doc.metadata).insert(SceneGenerator {
                seed: 0,
                pitches: vec![GeneratorPitch {
                    id: "pitch".into(),
                    pinned: None,
                    enabled: true,
                }],
                candidates: vec![GeneratorCandidate {
                    key: "missing.scene".into(),
                    weight: 1,
                }],
            });
            Ok(())
        })
        .unwrap_err();
    assert!(error.contains("unknown referenced scene"));
    assert_eq!(lib.members.len(), before);
    assert!(!lib.active().unwrap().dirty());
}

#[test]
fn failed_generator_candidate_restores_the_saved_recipe() {
    use civic_game::{LocalId, SceneGenerator};
    let f = Fixture::new();
    let mut lib = f.load();
    let empty = f.row().with_file_name("empty.scn.ron");
    lib.create(&f.codec(), &empty).unwrap();
    let root = f.row().with_file_name("generator.scn.ron");
    lib.create(&f.codec(), &root).unwrap();
    lib.edit(&f.codec(), |doc, _| {
        let pitch = doc
            .world
            .spawn((LocalId("pitch".into()), Placement::default()))
            .id();
        doc.entities.push(pitch);
        Ok(())
    })
    .unwrap();
    lib.extraction_selection.insert("pitch".into());
    capture(&mut lib).unwrap();
    persist(&mut lib, &f.codec()).unwrap();
    candidate(&mut lib, "empty").unwrap();
    assert!(
        persist(&mut lib, &f.codec())
            .unwrap_err()
            .contains("no solid footprint")
    );
    assert!(lib.generator.candidates.is_empty());
    assert!(
        lib.active()
            .unwrap()
            .doc
            .world
            .get::<SceneGenerator>(lib.active().unwrap().doc.metadata)
            .unwrap()
            .candidates
            .is_empty()
    );
}

#[test]
fn generated_preview_pin_and_bake_survive_save_and_reopen() {
    let f = Fixture::new();
    let mut lib = f.load();
    let path = f.row().with_file_name("generated.scene.scn.ron");
    lib.create(&f.codec(), &path).unwrap();
    lib.edit(&f.codec(), |doc, _| {
        for (name, x) in [("pitch-a", -5.), ("pitch-b", 5.)] {
            let entity = doc
                .world
                .spawn((
                    LocalId(name.into()),
                    Placement {
                        translation: Vec3::new(x, 0., 0.),
                        ..default()
                    },
                ))
                .id();
            doc.entities.push(entity);
        }
        Ok(())
    })
    .unwrap();
    lib.extraction_selection
        .extend(["pitch-a".into(), "pitch-b".into()]);
    capture(&mut lib).unwrap();
    candidate(&mut lib, "props.stall").unwrap();
    preview(&mut lib, &f.codec(), false).unwrap();
    assert_eq!(lib.generator.preview.len(), 2);
    lib.selected = "pitch-a".into();
    pin(&mut lib).unwrap();
    preview(&mut lib, &f.codec(), true).unwrap();
    persist(&mut lib, &f.codec()).unwrap();
    lib.save(&f.codec()).unwrap();
    let mut loaded_recipe = Library::default();
    loaded_recipe.open_path(&f.codec(), &path).unwrap();
    assert_eq!(loaded_recipe.generator.seed, lib.generator.seed);
    assert_eq!(
        loaded_recipe.generator.pitches[0].pinned.as_deref(),
        Some("props.stall")
    );
    preview(&mut loaded_recipe, &f.codec(), false).unwrap();
    assert_eq!(loaded_recipe.generator.preview, lib.generator.preview);
    assert_eq!(
        lib.generator.pitches[0].pinned.as_deref(),
        Some("props.stall")
    );
    let expected = lib.generator.preview.clone();
    let mut preview = App::new();
    preview
        .add_plugins(MinimalPlugins)
        .init_resource::<View>()
        .insert_resource(lib)
        .add_systems(Update, sync);
    preview.update();
    assert_eq!(
        preview
            .world_mut()
            .query::<&GeneratedPreview>()
            .iter(preview.world())
            .count(),
        2
    );
    assert!(
        preview
            .world_mut()
            .query::<&VisualKey>()
            .iter(preview.world())
            .count()
            >= 2
    );
    let mut lib = preview.world_mut().remove_resource::<Library>().unwrap();
    bake(&mut lib, &f.codec()).unwrap();
    for generated in &expected {
        let path = format!("generated-{}/counter", generated.pitch);
        let member = lib.members.iter().find(|m| m.path == path).unwrap();
        assert!(member.pose.translation().is_finite());
    }
    lib.save(&f.codec()).unwrap();
    let mut reopened = Library::default();
    reopened.open_path(&f.codec(), &path).unwrap();
    assert_eq!(reopened.generator.disabled.len(), 2);
    for generated in expected {
        assert!(
            reopened
                .members
                .iter()
                .any(|m| m.path == format!("generated-{}/counter", generated.pitch))
        );
    }
}

#[test]
fn duplicating_scene_gameplay_entities_preserves_their_components() {
    let f = Fixture::new();
    let mut lib = f.load();
    for (name, source, is_dialogue) in [
        (
            "mara",
            include_str!("../../fixtures/Scenes/Characters/mara.scn.ron"),
            true,
        ),
        (
            "performance-landing",
            include_str!("../../fixtures/Scenes/Interactables/performance-landing.scn.ron"),
            false,
        ),
    ] {
        let path = f.row().with_file_name(format!("{name}.scn.ron"));
        fs::write(&path, source).unwrap();
        lib.open_path(&f.codec(), &path).unwrap();
        lib.selected = name.into();
        f.edit(&mut lib, Edit::Duplicate).unwrap();
        let entity = lib.entity(lib.member().unwrap());
        if is_dialogue {
            assert!(entity.contains::<SceneDialogue>());
        } else {
            assert!(entity.contains::<SceneLanding>());
        }
    }
}

#[test]
fn extract_preserves_composed_transforms_and_saves_both_scenes() {
    let f = Fixture::new();
    let mut lib = f.load();
    let before = lib
        .members
        .iter()
        .map(|m| (m.path.clone(), m.pose.to_matrix()))
        .collect::<Vec<_>>();
    lib.extraction_selection
        .extend(["east".to_string(), "west".to_string()]);
    let path = f.row().with_file_name("pair.scn.ron");
    lib.extract(&f.codec(), &path).unwrap();
    assert_eq!(lib.selected, "pair");
    for (path, pose) in before {
        let nested = format!("pair/{path}");
        let current = lib.members.iter().find(|m| m.path == nested).unwrap();
        assert!(current.pose.to_matrix().abs_diff_eq(pose, 1e-5));
    }
    lib.history(&f.codec(), false).unwrap();
    assert!(lib.members.iter().any(|m| m.path == "east/counter"));
    lib.history(&f.codec(), true).unwrap();
    lib.save(&f.codec()).unwrap();
    lib.open("pair").unwrap();
    lib.save(&f.codec()).unwrap();
    let mut reopened = Library::default();
    reopened.open_path(&f.codec(), &f.row()).unwrap();
    assert_eq!(reopened.members.len(), 9);
}

#[test]
fn extraction_rejects_an_existing_file_without_changing_the_parent() {
    let f = Fixture::new();
    let mut lib = f.load();
    lib.extraction_selection.insert("east".into());
    assert!(lib.extract(&f.codec(), &f.row()).is_err());
    assert_eq!(lib.members.len(), 8);
    assert!(!lib.active().unwrap().dirty());
}

#[test]
fn quick_undo_survives_key_release_in_the_same_frame() {
    use crate::controls::{Action, shortcuts};
    let mut app = App::new();
    let mut keys = ButtonInput::default();
    keys.press(KeyCode::ControlLeft);
    keys.press(KeyCode::KeyZ);
    keys.release(KeyCode::KeyZ);
    keys.release(KeyCode::ControlLeft);
    app.insert_resource(keys)
        .init_resource::<InputFocus>()
        .add_message::<WindowCloseRequested>()
        .add_message::<Action>()
        .add_systems(Update, shortcuts);
    app.update();
    let mut actions = app.world_mut().resource_mut::<Messages<Action>>();
    assert!(matches!(actions.drain().next(), Some(Action::Undo)));
}

#[test]
fn leaving_inspector_commits_fields_and_save_writes_them() {
    use crate::{
        controls::{Action, process},
        panels::{Fonts, Input},
        viewport::View,
    };
    use bevy::{input_focus::InputFocus, text::EditableText};
    let fixture = Fixture::new();
    let library = fixture.load();
    let before = fs::read_to_string(fixture.row()).unwrap();
    let mut app = App::new();
    let mut root = AssetRoot::new(&fixture.root);
    root.register_source(&mut app);
    app.add_plugins((MinimalPlugins, root.asset_plugin(), SceneSchemaPlugin))
        .insert_resource(root)
        .insert_resource(library)
        .init_asset::<Font>()
        .init_resource::<Fonts>()
        .init_resource::<VisualCatalog>()
        .init_resource::<InputFocus>()
        .init_resource::<View>()
        .add_message::<Action>()
        .add_systems(Update, process);
    app.finish();
    app.cleanup();
    let field = app
        .world_mut()
        .spawn((
            Input {
                field: Field::Translation(0),
                initial: "0".into(),
            },
            EditableText::new("7"),
        ))
        .id();
    app.world_mut()
        .insert_resource(InputFocus::from_entity(field));
    app.update();
    assert!(!app.world().resource::<Library>().active().unwrap().dirty());
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
    assert!(app.world().resource::<Library>().active().unwrap().dirty());
    assert_eq!(fs::read_to_string(fixture.row()).unwrap(), before);
    app.world_mut().entity_mut(field).despawn();
    app.world_mut().write_message(Action::Save);
    app.update();
    assert!(!app.world().resource::<Library>().active().unwrap().dirty());
    assert_ne!(fs::read_to_string(fixture.row()).unwrap(), before);
    let saved = fs::read_to_string(fixture.row()).unwrap();
    let invalid = app
        .world_mut()
        .spawn((
            Input {
                field: Field::Translation(0),
                initial: "7".into(),
            },
            EditableText::new("invalid"),
        ))
        .id();
    app.world_mut()
        .insert_resource(InputFocus::from_entity(invalid));
    app.update();
    app.world_mut().resource_mut::<InputFocus>().clear();
    app.update();
    let library = app.world().resource::<Library>();
    assert!(library.problem);
    assert!(!library.active().unwrap().dirty());
    assert_eq!(fs::read_to_string(fixture.row()).unwrap(), saved);
}

pub(crate) struct Fixture {
    root: PathBuf,
    app: App,
}

impl Fixture {
    pub(crate) fn new() -> Self {
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let root = env::temp_dir().join(format!(
            "civic-editor-{}-{}",
            process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let folder = root.join("Scenes/Locations/Market");
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("row.scn.ron"), ROW).unwrap();
        fs::create_dir_all(root.join("Scenes/Props")).unwrap();
        fs::write(root.join("Scenes/Props/stall.scn.ron"), STALL).unwrap();
        let mut app = App::new();
        let assets = AssetRoot::new(&root);
        fs::write(root.join("fixture.civic.ron"), r#"{"scenes":"Scenes","startup":"Scenes/default-location.txt","visuals":"Scenes/visuals.json"}"#).unwrap();
        fs::write(root.join("Scenes/visuals.json"), "{}").unwrap();
        fs::write(
            assets.manifest().unwrap().path("startup").unwrap(),
            "locations.market.row",
        )
        .unwrap();
        app.insert_resource(assets);
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: root.display().to_string(),
                ..default()
            },
            CivicScenePlugin,
        ));
        app.finish();
        app.cleanup();
        Self { root, app }
    }

    fn row(&self) -> PathBuf {
        self.root.join("Scenes/Locations/Market/row.scn.ron")
    }

    pub(crate) fn codec(&self) -> Codec<'_> {
        Codec {
            schema: self.app.world().resource(),
            server: self.app.world().resource(),
        }
    }

    pub(crate) fn load(&self) -> Library {
        let mut lib = Library::default();
        lib.load(&self.row(), &self.codec()).unwrap();
        lib
    }

    fn edit(&self, lib: &mut Library, edit: Edit) -> Result<(), String> {
        lib.edit(&self.codec(), |doc, sel| edit.apply(doc, sel))
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn move_undo_save_and_spawn_the_same_linked_footprint() {
    let mut f = Fixture::new();
    let mut lib = f.load();
    assert_eq!(lib.selected, "east");
    assert_eq!(lib.members.len(), 8);
    lib.save(&f.codec()).unwrap();
    assert_eq!(fs::read_to_string(f.row()).unwrap(), ROW);
    f.edit(
        &mut lib,
        Edit::Transform(Placement {
            translation: Vec3::X * 8.5,
            ..default()
        }),
    )
    .unwrap();
    lib.history(&f.codec(), false).unwrap();
    assert!(!lib.active().unwrap().dirty());
    lib.history(&f.codec(), true).unwrap();
    assert!(lib.active().unwrap().dirty());
    lib.save(&f.codec()).unwrap();
    assert_eq!(
        fs::read_to_string(f.row()).unwrap(),
        ROW.replace("(6.4,", "(8.5,")
    );
    let mut reopened = f.load();
    reopened.selected = "east/counter".into();
    let item = reopened.member().unwrap();
    let expected = reopened
        .entity(item)
        .get::<SolidBox>()
        .unwrap()
        .obstacle(item.pose);
    assert_eq!(expected.center.x, 8.5);

    let ticket = f
        .app
        .world_mut()
        .spawn(SceneRequest::new(
            "locations.market.row",
            Placement::default(),
        ))
        .id();
    let start = Instant::now();
    loop {
        f.app.update();
        let world = f.app.world();
        assert!(world.get::<SceneError>(ticket).is_none());
        if world.get::<SceneInstance>(ticket).is_some() {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(1));
    }
    let world = f.app.world_mut();
    let mut counters = world.query::<(&ScenePose, &SolidBox)>();
    assert!(counters.iter(world).any(|(pose, shape)| {
        let live = shape.obstacle(pose.0);
        live.center == expected.center && live.half_axes == expected.half_axes
    }));
}

#[test]
fn source_edits_refresh_both_copies_and_preserve_parent_history() {
    let f = Fixture::new();
    let mut lib = f.load();
    f.edit(
        &mut lib,
        Edit::Fields(vec![(Field::Rotation(1), "90".into())]),
    )
    .unwrap();
    lib.open("props.stall").unwrap();
    f.edit(&mut lib, Edit::Fields(vec![(Field::Half(0), "1.5".into())]))
        .unwrap();
    lib.save(&f.codec()).unwrap();
    lib.open("locations.market.row").unwrap();
    assert!(
        lib.member()
            .unwrap()
            .pose
            .rotation()
            .abs_diff_eq(Quat::from_rotation_y(FRAC_PI_2), 1e-5)
    );
    assert_eq!(
        lib.members
            .iter()
            .filter(|item| lib
                .entity(item)
                .get::<SolidBox>()
                .is_some_and(|shape| shape.half_size.x == 1.5))
            .count(),
        2
    );
    lib.history(&f.codec(), false).unwrap();
    assert!(!lib.active().unwrap().dirty());
    assert_eq!(fs::read_to_string(f.row()).unwrap(), ROW);
}

#[test]
fn invalid_edits_leave_document_selection_and_history_intact() {
    let f = Fixture::new();
    let mut lib = f.load();
    for (field, value) in [
        (Field::Id, "west"),
        (Field::Translation(0), "NaN"),
        (Field::Scale(1), "0"),
        (Field::Rotation(2), "inf"),
        (Field::Link, "locations.market.row"),
        (Field::Link, "unknown"),
    ] {
        assert!(
            f.edit(&mut lib, Edit::Fields(vec![(field, value.into())]))
                .is_err()
        );
        assert_eq!(lib.selected, "east");
        assert_eq!(lib.members.len(), 8);
        assert!(!lib.active().unwrap().can_undo());
    }
    lib.selected = "east/counter".into();
    assert!(f.edit(&mut lib, Edit::Delete).is_err());
    assert!(!lib.active().unwrap().dirty());
}

#[test]
fn inserting_and_deleting_a_link_preserves_surviving_keys() {
    let f = Fixture::new();
    let mut lib = f.load();
    f.edit(&mut lib, Edit::New(Some("props.stall".into())))
        .unwrap();
    assert_eq!(lib.members.len(), 12);
    f.edit(&mut lib, Edit::Duplicate).unwrap();
    assert_eq!(lib.members.len(), 16);
    f.edit(&mut lib, Edit::Delete).unwrap();
    lib.selected = "stall-01".into();
    f.edit(&mut lib, Edit::Delete).unwrap();
    assert!(!lib.active().unwrap().dirty());
}

#[test]
fn save_refuses_to_overwrite_external_changes() {
    let f = Fixture::new();
    let mut lib = f.load();
    f.edit(
        &mut lib,
        Edit::Fields(vec![(Field::Rotation(1), "-90".into())]),
    )
    .unwrap();
    let external = format!("// Author note\n{ROW}");
    fs::write(f.row(), &external).unwrap();
    assert!(lib.save(&f.codec()).unwrap_err().contains("External edits"));
    assert!(lib.active().unwrap().dirty());
    assert_eq!(fs::read_to_string(f.row()).unwrap(), external);
    assert_eq!(fs::read_dir(f.row().parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn new_micro_scene_round_trips_xyz_fields_and_keeps_other_edits() {
    let f = Fixture::new();
    let mut lib = f.load();
    f.edit(&mut lib, Edit::Duplicate).unwrap();
    let path = f.row().with_file_name("roof.scn.ron");
    lib.create(&f.codec(), &path).unwrap();
    assert!(!path.exists());
    f.edit(&mut lib, Edit::New(Some("props.stall".into())))
        .unwrap();
    f.edit(
        &mut lib,
        Edit::Fields(vec![
            (Field::Translation(1), "4.5".into()),
            (Field::Rotation(0), "30".into()),
            (Field::Rotation(2), "75".into()),
            (Field::Scale(1), "2".into()),
        ]),
    )
    .unwrap();
    lib.save(&f.codec()).unwrap();
    assert!(lib.files["locations.market.row"].dirty());
    let mut reopened = Library::default();
    reopened.open_path(&f.codec(), &path).unwrap();
    let member = reopened.member().unwrap();
    let local = reopened.entity(member).get::<Placement>().unwrap();
    assert_eq!(local.translation, Vec3::Y * 4.5);
    assert_eq!(local.rotation_degrees, Vec3::new(30., 0., 75.));
    assert_eq!(local.scale, Vec3::new(1., 2., 1.));
    assert_eq!(reopened.members.len(), 4);
    assert!(reopened.create(&f.codec(), &path).is_err());
}

#[test]
fn new_district_has_a_spawn_and_first_save_respects_conflicts() {
    let f = Fixture::new();
    let mut lib = f.load();
    let path = f.row().with_file_name("district.scn.ron");
    lib.create(&f.codec(), &path).unwrap();

    fs::write(&path, "created externally").unwrap();
    assert!(lib.save(&f.codec()).is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), "created externally");
    assert!(lib.active().unwrap().dirty());
}

#[test]
fn scene_accepts_multiple_spawn_components() {
    let f = Fixture::new();
    let mut lib = f.load();
    let path = f.row().with_file_name("new.scn.ron");
    lib.create(&f.codec(), &path).unwrap();
    for _ in 0..2 {
        f.edit(&mut lib, Edit::New(None)).unwrap();
        f.edit(&mut lib, Edit::ToggleSpawn).unwrap();
    }
    lib.save(&f.codec()).unwrap();
    let mut opened = Library::default();
    opened.open_path(&f.codec(), &path).unwrap();
    assert_eq!(
        opened
            .members
            .iter()
            .filter(|m| opened.entity(m).contains::<PlayerSpawn>())
            .count(),
        2
    );
}

#[test]
fn capsule_round_trips_in_the_scene_editor() {
    let f = Fixture::new();
    let mut lib = f.load();
    let path = f.row().with_file_name("capsule.scn.ron");
    lib.create(&f.codec(), &path).unwrap();
    f.edit(&mut lib, Edit::New(None)).unwrap();
    f.edit(&mut lib, Edit::ToggleCapsule).unwrap();
    f.edit(
        &mut lib,
        Edit::Fields(vec![
            (Field::CapsuleRadius, "0.3".into()),
            (Field::CapsuleHalfSegment, "1.2".into()),
        ]),
    )
    .unwrap();
    lib.save(&f.codec()).unwrap();
    let mut opened = Library::default();
    opened.open_path(&f.codec(), &path).unwrap();
    let capsule = opened
        .members
        .iter()
        .find_map(|m| opened.entity(m).get::<SolidCapsule>())
        .unwrap();
    assert_eq!(capsule.radius, 0.3);
    assert_eq!(capsule.half_segment, 1.2);
}

#[test]
fn sphere_round_trips_in_the_scene_editor() {
    let f = Fixture::new();
    let mut lib = f.load();
    let path = f.row().with_file_name("sphere.scn.ron");
    lib.create(&f.codec(), &path).unwrap();
    f.edit(&mut lib, Edit::New(None)).unwrap();
    f.edit(&mut lib, Edit::ToggleSphere).unwrap();
    f.edit(
        &mut lib,
        Edit::Fields(vec![(Field::SphereRadius, "0.7".into())]),
    )
    .unwrap();
    lib.save(&f.codec()).unwrap();
    let mut opened = Library::default();
    opened.open_path(&f.codec(), &path).unwrap();
    let sphere = opened
        .members
        .iter()
        .find_map(|m| opened.entity(m).get::<SolidSphere>())
        .unwrap();
    assert_eq!(sphere.radius, 0.7);
}

#[test]
fn switching_projects_reloads_identical_paths_and_preserves_unsaved_work() {
    use crate::{
        controls::{Action, process},
        panels::{FileName, Fonts},
        viewport::View,
    };
    use bevy::{input_focus::InputFocus, text::EditableText, world_serialization::DynamicWorld};
    use civic_client::VisualCatalog;
    use civic_game::{AssetRoot, SceneSchemaPlugin};
    let first = Fixture::new();
    let second = Fixture::new();
    fs::write(
        second.row(),
        ROW.replace("locations.market.row", "district"),
    )
    .unwrap();
    fs::write(second.root.join("Scenes/default-location.txt"), "district").unwrap();
    let json = second.root.join("Scenes/visuals.json");
    fs::write(&json, "invalid").unwrap();
    let mut app = App::new();
    let mut root = AssetRoot::new(&first.root);
    root.register_source(&mut app);
    app.add_plugins((MinimalPlugins, root.asset_plugin(), SceneSchemaPlugin))
        .insert_resource(root)
        .insert_resource(first.load())
        .init_asset::<Font>()
        .init_resource::<Fonts>()
        .init_resource::<VisualCatalog>()
        .init_resource::<InputFocus>()
        .init_resource::<View>()
        .add_message::<Action>()
        .add_systems(Update, process);
    app.finish();
    app.cleanup();
    let action = |app: &mut App, action| {
        app.world_mut().write_message(action);
        app.update();
    };
    let handle = |app: &App| {
        let path = app
            .world()
            .resource::<AssetRoot>()
            .asset_path("Scenes/Locations/Market/row.scn.ron");
        app.world()
            .resource::<AssetServer>()
            .load::<DynamicWorld>(path)
    };
    let previous = handle(&app);
    action(&mut app, Action::AssetFolder);
    app.world_mut()
        .spawn((FileName, EditableText::new(second.root.to_string_lossy())));
    action(&mut app, Action::Apply);
    assert!(app.world().resource::<Library>().problem);
    assert_eq!(handle(&app), previous);
    assert_eq!(
        app.world().resource::<Library>().active,
        "locations.market.row"
    );

    fs::write(json, r#"{"new.avatar":{"behavior":"character"}}"#).unwrap();
    action(&mut app, Action::Apply);
    assert_eq!(app.world().resource::<Library>().active, "district");
    assert!(
        app.world()
            .resource::<VisualCatalog>()
            .contains("new.avatar")
    );
    let next = handle(&app);
    assert_ne!(previous, next);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        app.update();
        let worlds = app.world().resource::<Assets<DynamicWorld>>();
        if worlds.contains(&previous) && worlds.contains(&next) {
            let registry = app.world().resource::<AppTypeRegistry>().read();
            assert!(
                worlds
                    .get(&next)
                    .unwrap()
                    .serialize(&registry)
                    .unwrap()
                    .contains("district")
            );
            assert!(
                worlds
                    .get(&previous)
                    .unwrap()
                    .serialize(&registry)
                    .unwrap()
                    .contains("locations.market.row")
            );
            break;
        }
        assert!(
            Instant::now() < deadline,
            "multiple project sources failed to resolve"
        );
        thread::sleep(Duration::from_millis(1));
    }
    action(&mut app, Action::Change(Edit::New(None)));
    action(&mut app, Action::AssetFolder);
    let lib = app.world().resource::<Library>();
    assert!(lib.problem && lib.dialog.is_none());
    assert!(lib.active().unwrap().dirty());
    assert_eq!(handle(&app), next);
}

#[test]
fn saved_scene_can_be_selected_as_startup_using_its_key() {
    use civic_game::{AssetRoot, SceneCatalog};
    let fixture = Fixture::new();
    let root = AssetRoot::new(&fixture.root);
    let mut lib = Library::default();
    load_documents(
        &mut lib,
        &root,
        &root.path().join("Scenes"),
        &fixture.codec(),
    )
    .unwrap();
    let visuals = VisualCatalog::default();
    let path = fixture.row().with_file_name("lobby.scn.ron");
    lib.create(&fixture.codec(), &path).unwrap();
    fixture.edit(&mut lib, Edit::New(None)).unwrap();
    lib.save_all(&fixture.codec()).unwrap();
    assert!(set_startup(&mut lib, &root, &visuals).is_err());
    fixture.edit(&mut lib, Edit::ToggleSpawn).unwrap();
    lib.save_all(&fixture.codec()).unwrap();
    set_startup(&mut lib, &root, &visuals).unwrap();
    fs::rename(path, fixture.row().with_file_name("renamed.scn.ron")).unwrap();
    let catalog = SceneCatalog::load(root.path()).unwrap();
    assert_eq!(catalog.default_location(), "lobby");
    fs::write(root.path().join("Scenes/duplicate.scn.ron"), ROW).unwrap();
    assert!(
        SceneCatalog::load(root.path())
            .err()
            .unwrap()
            .contains("duplicate")
    );
}
