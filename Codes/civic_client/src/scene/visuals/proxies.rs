use bevy::prelude::*;
use civic_game::ClientSceneEntity;

/// World-space centers and half-extents to display until scene visuals are ready.
#[derive(Component)]
pub(crate) struct LoadingFootprints(pub Vec<(Vec3, Vec3)>);

pub(super) fn build_loading_proxies(
    mut commands: Commands,
    proxies: Query<(Entity, &LoadingFootprints), Added<LoadingFootprints>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, footprints) in &proxies {
        let material = materials.add(Color::srgb(0.55, 0.56, 0.58));
        commands.entity(entity).with_children(|parent| {
            for &(center, half) in &footprints.0 {
                if !center.is_finite() || !half.is_finite() || half.min_element() <= 0. {
                    continue;
                }
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::from_size(half * 2.))),
                    MeshMaterial3d(material.clone()),
                    Transform::from_translation(center),
                ));
            }
        });
    }
}

pub(super) fn ensure_scene_visibility(
    mut commands: Commands,
    entities: Query<Entity, (With<ClientSceneEntity>, Without<Visibility>)>,
) {
    for entity in &entities {
        commands.entity(entity).insert(Visibility::default());
    }
}
