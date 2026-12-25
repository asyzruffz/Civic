use super::visuals_ready;
use crate::{
    assets::ClientAssets,
    camera::{ControlledCamera, OrbitCamera},
    character::{LocallyControlled, spawn_character},
    session::Session,
};
use bevy::{input_focus::InputFocus, prelude::*};
use civic_game::{
    AreaObstacles, Placement, SceneCatalog, SceneContent, SceneError, SceneInstance, SceneRequest,
    Terrain,
};

#[derive(Resource, Default)]
pub(crate) struct ClientScene {
    pub root: Option<Entity>,
    pub ready: bool,
    pub error: Option<String>,
}

pub(super) fn load(
    mut commands: Commands,
    mut scene: ResMut<ClientScene>,
    catalog: Res<SceneCatalog>,
) {
    retry(&mut commands, &mut scene, &catalog);
}

pub(crate) fn retry(commands: &mut Commands, scene: &mut ClientScene, catalog: &SceneCatalog) {
    if let Some(root) = scene.root.take() {
        commands.entity(root).despawn();
    }
    scene.ready = false;
    scene.error = None;
    scene.root = Some(
        commands
            .spawn((
                SceneRequest::for_client(catalog.default_location(), Placement::default()),
                Visibility::default(),
            ))
            .id(),
    );
}

pub(super) fn check(world: &mut World) {
    if world
        .resource::<SceneCatalog>()
        .default_location()
        .is_empty()
        && let SceneContent::Failed(error) = world.resource::<SceneContent>()
    {
        let message = error.clone();
        world.resource_mut::<ClientScene>().error = Some(message);
        return;
    }
    let Some(root) = world.resource::<ClientScene>().root else {
        return;
    };
    if let Some(error) = world.get::<SceneError>(root) {
        let message = error.to_string();
        world.resource_mut::<ClientScene>().error = Some(message);
        return;
    }
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    match visuals_ready(world, root) {
        Ok(ready) => world.resource_mut::<ClientScene>().ready = ready,
        Err(error) => world.resource_mut::<ClientScene>().error = Some(error),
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
    mut focus: ResMut<InputFocus>,
    mut obstacles: ResMut<AreaObstacles>,
    mut terrain: ResMut<Terrain>,
    mut scene: ResMut<ClientScene>,
) {
    focus.clear();
    obstacles.0.clear();
    terrain.0.clear();
    if let Some(root) = scene.root.take() {
        commands.entity(root).try_despawn();
    }
    scene.ready = false;
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
