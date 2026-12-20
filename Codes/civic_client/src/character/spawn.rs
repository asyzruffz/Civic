//! Reusable local character control and visual locomotion.

use crate::{
    animation::{AnimationRequest, AnimationRig},
    assets::CharacterAssets,
};
use bevy::prelude::*;
use civic_game::{Character, MoveIntent, Position, Velocity};

use super::*;

pub fn spawn_character(
    commands: &mut Commands,
    assets: &CharacterAssets,
    position: Vec3,
) -> Entity {
    let owner = commands
        .spawn((
            Character,
            Position(position),
            MoveIntent::default(),
            Velocity::default(),
            CharacterView,
            Transform::from_translation(position + Vec3::Y * 0.02),
            Visibility::default(),
        ))
        .id();
    commands.entity(owner).with_children(|parent| {
        parent.spawn((
            WorldAssetRoot(assets.scene.clone()),
            Transform::from_scale(Vec3::splat(assets.scale)),
            AnimationRig {
                graph: assets.graph.clone(),
                root_name: assets.skeleton_root.clone(),
            },
            AnimationRequest::looping(assets.idle),
            Locomotion {
                owner,
                idle: assets.idle,
                walk: assets.walk,
                run: assets.run,
            },
        ));
    });
    owner
}
