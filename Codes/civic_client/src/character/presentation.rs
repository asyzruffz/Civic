//! Reusable local character control and visual locomotion.

use crate::animation::AnimationRequest;
use bevy::prelude::*;
use civic_game::{Position, RunIntent, Terrain, Velocity};

use super::*;

pub(super) fn synchronize(
    terrain: Res<Terrain>,
    mut characters: Query<(&Position, &Velocity, &mut Transform), With<CharacterView>>,
) {
    for (position, velocity, mut transform) in &mut characters {
        transform.translation = Vec3::new(
            position.0.x,
            terrain.height_at(position.0) + 0.02,
            position.0.y,
        );
        if velocity.0.length_squared() > 0.001 {
            transform.rotation = Quat::from_rotation_y(velocity.0.x.atan2(velocity.0.y));
        }
    }
}

pub(super) fn locomotion(
    characters: Query<(&Velocity, &RunIntent)>,
    settings: Res<AnimationSpeedSettings>,
    mut models: Query<(&Locomotion, &mut AnimationRequest)>,
) {
    for (model, mut request) in &mut models {
        let Ok((velocity, run)) = characters.get(model.owner) else {
            continue;
        };
        let speed = velocity.0.length();
        let mut next = AnimationRequest::looping(if speed < 0.01 {
            model.idle
        } else if run.0 {
            model.run
        } else {
            model.walk
        });
        if speed >= 0.01 {
            let reference = if run.0 {
                settings.run_reference
            } else {
                settings.walk_reference
            };
            next.speed = speed / reference;
        }
        if *request != next {
            *request = next;
        }
    }
}
