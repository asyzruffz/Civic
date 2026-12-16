use super::SandboxEntity;
use crate::{
    assets::ClientAssets,
    camera::{ControlledCamera, OrbitCamera},
    character::{LocallyControlled, spawn_character},
};
use bevy::prelude::*;
use civic_game::PlayableArea;

pub(super) fn setup(
    mut commands: Commands,
    area: Res<PlayableArea>,
    assets: Res<ClientAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let ground = materials.add(Color::srgb(0.43, 0.57, 0.37));
    let stone = materials.add(Color::srgb(0.68, 0.65, 0.55));
    commands.spawn((
        SandboxEntity,
        Mesh3d(meshes.add(Cuboid::new(
            area.half_size.x * 2.0,
            0.2,
            area.half_size.y * 2.0,
        ))),
        MeshMaterial3d(ground),
        Transform::from_xyz(0.0, -0.1, 0.0),
    ));
    for (position, size) in [
        (
            Vec3::new(0.0, 0.2, -area.half_size.y),
            Vec3::new(area.half_size.x * 2.0, 0.4, 0.25),
        ),
        (
            Vec3::new(0.0, 0.2, area.half_size.y),
            Vec3::new(area.half_size.x * 2.0, 0.4, 0.25),
        ),
        (
            Vec3::new(-area.half_size.x, 0.2, 0.0),
            Vec3::new(0.25, 0.4, area.half_size.y * 2.0),
        ),
        (
            Vec3::new(area.half_size.x, 0.2, 0.0),
            Vec3::new(0.25, 0.4, area.half_size.y * 2.0),
        ),
    ] {
        commands.spawn((
            SandboxEntity,
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(position),
        ));
    }
    // Flush paving gives the small area a clear sense of scale without obstacles.
    let paving = materials.add(Color::srgb(0.73, 0.70, 0.60));
    let tile = meshes.add(Cuboid::new(1.8, 0.02, 1.8));
    for x in -4..=4 {
        commands.spawn((
            SandboxEntity,
            Mesh3d(tile.clone()),
            MeshMaterial3d(paving.clone()),
            Transform::from_xyz(x as f32 * 2.0, 0.01, 0.0),
        ));
    }
    let character = spawn_character(&mut commands, &assets.character, Vec2::ZERO);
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
