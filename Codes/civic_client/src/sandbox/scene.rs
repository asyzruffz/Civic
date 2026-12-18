use super::SandboxEntity;
use crate::{
    assets::ClientAssets,
    camera::{ControlledCamera, OrbitCamera},
    character::{LocallyControlled, spawn_character},
};
use bevy::prelude::*;
use civic_game::{AreaObstacles, PlayableArea, Terrain};

mod market;
mod targets;

pub(super) fn setup(
    mut commands: Commands,
    mut area: ResMut<PlayableArea>,
    assets: Res<ClientAssets>,
    mut obstacles: ResMut<AreaObstacles>,
    mut terrain: ResMut<Terrain>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    area.half_size = Vec2::splat(market::AREA_HALF_SIZE);
    market::build(
        &mut commands,
        &area,
        &assets.market,
        &mut obstacles,
        &mut terrain,
        &mut meshes,
        &mut materials,
    );
    targets::spawn_targets(&mut commands, &assets, &mut meshes, &mut materials);
    let character = spawn_character(&mut commands, &assets.character, Vec2::new(0.0, 1.0));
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
