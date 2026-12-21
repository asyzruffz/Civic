use bevy::prelude::*;
use civic_game::ClientSceneEntity;

pub(super) fn build_loading_proxies(
    mut commands: Commands,
    proxies: Query<
        (Entity, &crate::session::scenes::LoadingFootprints),
        Added<crate::session::scenes::LoadingFootprints>,
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, footprints) in &proxies {
        let material = materials.add(Color::srgb(0.55, 0.56, 0.58));
        commands.entity(entity).with_children(|parent| {
            for footprint in &footprints.0 {
                let center = Vec3::from_array(footprint.center);
                let half = Vec3::from_array(footprint.half_size);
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
