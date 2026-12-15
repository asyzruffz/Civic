use bevy::prelude::*;
use civic_game::{Character, Position};

#[derive(Resource, Default)]
pub(super) struct Orbit(pub f32);

#[derive(Component)]
pub(super) struct FollowCamera;

pub(super) fn follow(
    orbit: Res<Orbit>,
    player: Query<&Position, With<Character>>,
    mut cameras: Query<&mut Transform, With<FollowCamera>>,
) {
    let Ok(position) = player.single() else {
        return;
    };
    let target = Vec3::new(position.0.x, 0.6, position.0.y);
    let offset = Vec3::new(orbit.0.sin() * 12.0, 16.0, orbit.0.cos() * 12.0);
    for mut transform in &mut cameras {
        *transform = Transform::from_translation(target + offset).looking_at(target, Vec3::Y);
    }
}
