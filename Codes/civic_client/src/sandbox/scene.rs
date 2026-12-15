use super::{
    SandboxEntity,
    camera::{FollowCamera, Orbit},
};
use bevy::prelude::*;
use civic_game::{Character, MoveIntent, Position, WalkingArea};

pub(super) fn setup(
    mut commands: Commands,
    area: Res<WalkingArea>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut orbit: ResMut<Orbit>,
) {
    orbit.0 = 0.0;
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
    commands
        .spawn((
            SandboxEntity,
            Character,
            Position::default(),
            MoveIntent::default(),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|parent| {
            parent.spawn((
                WorldAssetRoot(
                    server.load(GltfAssetLabel::Scene(0).from_asset("3D/characters/resident.glb")),
                ),
                Transform::from_scale(Vec3::splat(1.8)),
            ));
        });
    commands.spawn((
        SandboxEntity,
        DirectionalLight {
            illuminance: 12000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(6.0, 12.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        SandboxEntity,
        Camera3d::default(),
        FollowCamera,
        Transform::default(),
    ));
}

pub(super) fn sync_character(
    mut players: Query<(&Position, &MoveIntent, &mut Transform), With<Character>>,
) {
    for (position, intent, mut transform) in &mut players {
        transform.translation = Vec3::new(position.0.x, 0.02, position.0.y);
        if intent.0.length_squared() > 0.001 {
            transform.rotation = Quat::from_rotation_y(intent.0.x.atan2(intent.0.y));
        }
    }
}
