use crate::{
    assets::ClientAssets,
    camera::{ControlledCamera, OrbitCamera},
    character::{LocallyControlled, spawn_character},
    session::Session,
};
use bevy::prelude::*;
use civic_game::{Placement, SceneError, SceneInstance, SceneInstanceMode, SceneRequest};

#[derive(Resource, Default)]
pub(crate) struct ClientScene {
    pub root: Option<Entity>,
    pub ready: bool,
    pub error: Option<String>,
}

pub(super) fn load(mut commands: Commands, mut scene: ResMut<ClientScene>) {
    retry(&mut commands, &mut scene);
}

pub(crate) fn retry(commands: &mut Commands, scene: &mut ClientScene) {
    if let Some(root) = scene.root.take() {
        commands.entity(root).despawn();
    }
    scene.ready = false;
    scene.error = None;
    scene.root = Some(
        commands
            .spawn((
                SceneRequest::with_mode(
                    "market.root",
                    Placement::default(),
                    SceneInstanceMode::Client,
                ),
                Visibility::default(),
            ))
            .id(),
    );
}

pub(super) fn check(
    mut scene: ResMut<ClientScene>,
    query: Query<(Option<&SceneInstance>, Option<&SceneError>)>,
) {
    let Some(root) = scene.root else { return };
    if let Ok((instance, error)) = query.get(root) {
        if let Some(error) = error {
            scene.error = Some(error.to_string());
        }
        scene.ready = instance.is_some();
    }
}

pub(super) fn unload(mut commands: Commands, mut scene: ResMut<ClientScene>) {
    if let Some(root) = scene.root.take() {
        commands.entity(root).try_despawn();
    }
    scene.ready = false;
    scene.error = None;
}

#[derive(Component)]
pub(super) struct SandboxEntity;

pub(super) fn setup(mut commands: Commands, assets: Res<ClientAssets>, session: Res<Session>) {
    let position = session.position().unwrap_or(Vec3::ZERO);
    let character = spawn_character(&mut commands, &assets.character, position);
    commands.entity(character).insert(SandboxEntity);
    commands.spawn((
        SandboxEntity,
        DirectionalLight {
            illuminance: 12000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(6.0, 12.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    let camera = commands
        .spawn((
            SandboxEntity,
            Camera3d::default(),
            ControlledCamera,
            OrbitCamera::new(character),
            Transform::default(),
        ))
        .id();
    commands
        .entity(character)
        .insert(LocallyControlled { camera });
}

pub(super) fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<SandboxEntity>>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
    mut obstacles: ResMut<civic_game::AreaObstacles>,
    mut terrain: ResMut<civic_game::Terrain>,
    mut area: ResMut<civic_game::PlayableArea>,
    mut scene: ResMut<ClientScene>,
) {
    focus.clear();
    obstacles.0.clear();
    terrain.0.clear();
    *area = civic_game::PlayableArea::default();
    if let Some(root) = scene.root.take() {
        commands.entity(root).try_despawn();
    }
    scene.ready = false;
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

#[cfg(test)]
mod tests {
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
    use civic_game::{AreaObstacle, CivicScenePlugin, Interactable, WorldLanding};
    use std::time::{Duration, Instant};

    fn fixture() -> (App, Dir) {
        let files = Dir::default();
        let source = files.clone();
        let mut app = App::new();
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
        let base = std::path::Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../Assets/Scenes/Market"
        ));
        for (folder, files_only) in [("", false), ("Groups", true), ("Parts", true)] {
            for entry in std::fs::read_dir(base.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                if !path.is_file() {
                    continue;
                }
                let name = path.file_name().unwrap().to_string_lossy();
                if !name.ends_with(".scn.ron") {
                    continue;
                }
                let asset = if files_only {
                    format!("Scenes/Market/{folder}/{name}")
                } else {
                    format!("Scenes/Market/{name}")
                };
                files.insert_asset_text(
                    asset.as_str().as_ref(),
                    &std::fs::read_to_string(&path).unwrap(),
                );
            }
        }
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
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn client_scene_loads_without_gameplay_components_and_cleans_up() {
        let (mut app, files) = fixture();
        populate(&files);
        advance(&mut app, true);
        let root = app.world().resource::<ClientScene>().root.unwrap();
        let asset_id = app
            .world()
            .get::<civic_game::SceneInstance>(root)
            .unwrap()
            .handle
            .id();
        let descendant = civic_game::SceneInstance::find(
            app.world(),
            root,
            "stalls/northwest-stall/northwest-stall",
        )
        .unwrap();
        assert!(
            app.world()
                .get::<civic_game::VisualKey>(descendant)
                .is_some()
        );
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
                .resource::<Assets<bevy::world_serialization::DynamicWorld>>()
                .contains(asset_id)
        );
    }

    #[test]
    fn failed_scene_can_be_retried_after_assets_become_available() {
        let (mut app, files) = fixture();
        advance(&mut app, false);
        let failed = app.world().resource::<ClientScene>().root.unwrap();
        populate(&files);
        app.world_mut()
            .run_system_once(|mut commands: Commands, mut scene: ResMut<ClientScene>| {
                retry(&mut commands, &mut scene)
            })
            .unwrap();
        app.world_mut().flush();
        advance(&mut app, true);
        assert!(app.world().get_entity(failed).is_err());
        assert!(app.world().resource::<ClientScene>().error.is_none());
    }

    #[test]
    fn missing_nested_scene_can_be_retried_after_it_is_restored() {
        let (mut app, files) = fixture();
        populate(&files);
        let path = std::path::Path::new("Scenes/Market/Parts/northwest-stall.scn.ron");
        files.remove_asset(path).unwrap();
        advance(&mut app, false);
        files.insert_asset_text(
            path,
            include_str!("../../../../Assets/Scenes/Market/Parts/northwest-stall.scn.ron"),
        );
        app.world_mut()
            .run_system_once(|mut commands: Commands, mut scene: ResMut<ClientScene>| {
                retry(&mut commands, &mut scene)
            })
            .unwrap();
        app.world_mut().flush();
        advance(&mut app, true);
    }
}
