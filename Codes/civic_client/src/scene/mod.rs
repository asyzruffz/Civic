mod market;
mod targets;

use crate::{
    assets::ClientAssets,
    camera::{ControlledCamera, OrbitCamera},
    character::{LocallyControlled, spawn_character},
    flow::Screen,
};
use bevy::prelude::*;
use civic_game::{AreaObstacles, PlayableArea, Terrain};

pub(crate) struct SandboxPlugin;

#[derive(Component)]
struct SandboxEntity;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Sandbox), setup)
            .add_systems(OnExit(Screen::Sandbox), cleanup);
    }
}

fn setup(
    mut commands: Commands,
    mut area: ResMut<PlayableArea>,
    assets: Res<ClientAssets>,
    mut obstacles: ResMut<AreaObstacles>,
    mut terrain: ResMut<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (shared_area, shared_obstacles, shared_terrain) = civic_game::market_geometry();
    *area = shared_area;
    market::build(
        &mut commands,
        &area,
        &assets.market,
        &mut obstacles,
        &mut terrain,
        &mut meshes,
        &mut materials,
    );
    *obstacles = shared_obstacles;
    *terrain = shared_terrain;
    targets::spawn_targets(&mut commands, &assets, &mut meshes, &mut materials);
    let character = spawn_character(&mut commands, &assets.character, civic_game::PLAYER_SPAWN);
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

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<SandboxEntity>>,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
    mut obstacles: ResMut<civic_game::AreaObstacles>,
    mut terrain: ResMut<civic_game::Terrain>,
    mut area: ResMut<civic_game::PlayableArea>,
) {
    focus.clear();
    obstacles.0.clear();
    terrain.0.clear();
    *area = civic_game::PlayableArea::default();
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
