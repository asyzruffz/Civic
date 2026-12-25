use super::*;
use bevy::{
    asset::{
        AssetPlugin,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    },
    ecs::system::RunSystemOnce,
};
use civic_game::{
    AreaObstacle, AssetRoot, CivicScenePlugin, Interactable, SceneInstance, VisualKey, WorldLanding,
};
use std::{
    fs,
    path::Path,
    thread,
    time::{Duration, Instant},
};

fn fixture() -> (App, Dir) {
    let files = Dir::default();
    let source = files.clone();
    let mut app = App::new();
    app.insert_resource(AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )));
    app.register_asset_source(
        AssetSourceId::Default,
        AssetSourceBuilder::new(move || {
            Box::new(MemoryAssetReader {
                root: source.clone(),
            })
        }),
    )
    .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin))
    .init_resource::<ClientScene>()
    .add_systems(Startup, load)
    .add_systems(Update, check);
    app.finish();
    app.cleanup();
    (app, files)
}

fn populate(files: &Dir) {
    fn add(files: &Dir, base: &Path, dir: &Path) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                add(files, base, &path);
            } else {
                let asset = format!(
                    "Scenes/{}",
                    path.strip_prefix(base)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/")
                );
                files.insert_asset_text(
                    asset.as_str().as_ref(),
                    &fs::read_to_string(&path).unwrap(),
                );
            }
        }
    }
    let base = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/Scenes"));
    add(files, base, base);
}

fn advance(app: &mut App, ready: bool) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        app.update();
        let status = app.world().resource::<ClientScene>();
        if (ready && status.ready) || (!ready && status.error.is_some()) {
            return;
        }
        assert!(Instant::now() < deadline, "scene loading timed out");
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn client_scene_loads_without_gameplay_components_and_cleans_up() {
    let (mut app, files) = fixture();
    populate(&files);
    advance(&mut app, true);
    let root = app.world().resource::<ClientScene>().root.unwrap();
    let asset_id = app.world().get::<SceneInstance>(root).unwrap().handle.id();
    let descendant =
        SceneInstance::find(app.world(), root, "stalls/northwest-stall/market-stall").unwrap();
    assert!(app.world().get::<VisualKey>(descendant).is_some());
    assert!(app.world().get::<AreaObstacle>(descendant).is_none());
    let world = app.world_mut();
    let mut landings = world.query::<&WorldLanding>();
    assert_eq!(landings.iter(world).count(), 0);
    let mut interactions = world.query::<&Interactable>();
    assert_eq!(interactions.iter(world).count(), 0);
    world.run_system_once(unload).unwrap();
    world.flush();
    assert!(world.get_entity(root).is_err());
    assert!(world.get_entity(descendant).is_err());
    for _ in 0..12 {
        app.update();
    }
    assert!(
        !app.world()
            .resource::<Assets<DynamicWorld>>()
            .contains(asset_id)
    );
}

#[test]
fn failed_scene_can_be_retried_after_assets_become_available() {
    let (mut app, files) = fixture();
    advance(&mut app, false);
    let failed = app.world().resource::<ClientScene>().root.unwrap();
    populate(&files);
    app.world_mut().run_system_once(load).unwrap();
    app.world_mut().flush();
    advance(&mut app, true);
    assert!(app.world().get_entity(failed).is_err());
    assert!(app.world().resource::<ClientScene>().error.is_none());
}

#[test]
fn missing_nested_scene_can_be_retried_after_it_is_restored() {
    let (mut app, files) = fixture();
    populate(&files);
    let path = Path::new("Scenes/Props/market-stall.scn.ron");
    files.remove_asset(path).unwrap();
    advance(&mut app, false);
    files.insert_asset_text(
        path,
        include_str!("../../../fixtures/Scenes/Props/market-stall.scn.ron"),
    );
    app.world_mut().run_system_once(load).unwrap();
    app.world_mut().flush();
    advance(&mut app, true);
}
