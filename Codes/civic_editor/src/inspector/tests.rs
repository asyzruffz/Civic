use super::*;
use bevy::asset::{
    AssetPlugin,
    io::{
        AssetSourceBuilder, AssetSourceId,
        memory::{Dir, MemoryAssetReader},
    },
};
use civic_game::{
    AssetRoot, CivicScenePlugin, Interactable, Interaction, SCENE_VERSION, SceneCatalog,
    SceneError, SceneInfo, SceneInstance, SceneRequest, WorldLanding,
};
use std::{
    thread,
    time::{Duration, Instant},
};

#[test]
fn authored_components_round_trip_into_gameplay() {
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
    .insert_resource(SceneCatalog::default())
    .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin));
    app.finish();
    app.cleanup();

    let path = "Scenes/lounge.scn.ron";
    let mut world = World::new();
    let metadata = world
        .spawn(SceneInfo {
            key: "lounge".into(),
            version: SCENE_VERSION,
        })
        .id();
    let mut doc = SceneDocument {
        metadata,
        world,
        entities: vec![],
    };
    let mut selected = String::new();
    for edit in [
        Edit::New(None),
        Edit::ToggleDialogue,
        Edit::AddMessage,
        Edit::AddMessage,
        Edit::ToggleLanding,
        Edit::Fields(vec![
            (Field::Id, "stage".into()),
            (Field::Speaker, "Host".into()),
            (Field::DialogueRange, "3.5".into()),
            (Field::Message(0), "Welcome!".into()),
            (Field::Message(2), "Enjoy the show.".into()),
            (Field::HalfWidth, "4".into()),
            (Field::Height, "1.5".into()),
            (Field::BackZ, "-5".into()),
            (Field::PlatformFrontZ, "-2".into()),
            (Field::RampEndZ, "1".into()),
            (Field::Translation(0), "8".into()),
        ]),
        Edit::RemoveMessage(1),
    ] {
        edit.apply(&mut doc, &mut selected).unwrap();
    }
    let text = doc.serialize(app.world().resource()).unwrap();
    files.insert_asset_text(path.as_ref(), &text);
    app.world_mut()
        .resource_mut::<SceneCatalog>()
        .register("lounge", path)
        .unwrap();
    let ticket = app
        .world_mut()
        .spawn(SceneRequest::new("lounge", Placement::default()))
        .id();
    let deadline = Instant::now() + Duration::from_secs(5);
    while app.world().get::<SceneInstance>(ticket).is_none() {
        app.update();
        if let Some(error) = app.world().get::<SceneError>(ticket) {
            panic!("{error}");
        }
        assert!(Instant::now() < deadline, "scene loading timed out");
        thread::sleep(Duration::from_millis(1));
    }
    let stage = SceneInstance::find(app.world(), ticket, "stage").unwrap();
    let target = app.world().get::<Interactable>(stage).unwrap();
    let Interaction::Dialogue { speaker, messages } = &target.interaction else {
        panic!("expected authored stage dialogue");
    };
    assert_eq!(speaker.as_deref(), Some("Host"));
    assert_eq!(messages, &["Welcome!", "Enjoy the show."]);
    assert_eq!(target.range, 3.5);
    let landing = app.world().get::<WorldLanding>(stage).unwrap();
    assert_eq!(landing.height_at(Vec3::new(8., 0., -0.5)), Some(0.75));
    assert_eq!(landing.height_at(Vec3::new(13., 0., -0.5)), None);
}

#[test]
fn separate_collision_boxes_share_the_model_scene_without_copying_its_visual() {
    let mut world = World::new();
    let metadata = world
        .spawn(SceneInfo {
            key: "shelter".into(),
            version: SCENE_VERSION,
        })
        .id();
    let pose = Placement {
        translation: Vec3::X,
        ..default()
    };
    let mesh = world
        .spawn((LocalId("roof".into()), pose, VisualKey("roof".into())))
        .id();
    let mut doc = SceneDocument {
        world,
        metadata,
        entities: vec![mesh],
    };
    let mut selection = String::from("roof");
    for index in 1..=2 {
        Edit::AddCollider.apply(&mut doc, &mut selection).unwrap();
        let part = doc.world.entity(doc.entities[index]);
        assert!(part.contains::<SolidBox>());
        assert!(!part.contains::<VisualKey>());
        assert_eq!(part.get::<Placement>(), Some(&pose));
        assert_eq!(selection, format!("collider-{index:02}"));
    }
    assert!(!doc.world.entity(mesh).contains::<SolidBox>());
}
