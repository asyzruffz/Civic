//! Reusable local character control and visual locomotion.
#[cfg(test)]
#[path = "tests/character.rs"]
mod tests;
use crate::{
    animation::{AnimationRequest, AnimationRig},
    assets::CharacterAssets,
    camera::OrbitCamera,
    input::{ControlSystems, PlayerInput},
};
use bevy::prelude::*;
use civic_game::{Character, MoveIntent, Position, Velocity};

pub struct CharacterPresentationPlugin;

#[derive(Component)]
pub struct LocallyControlled {
    pub camera: Entity,
}

#[derive(Component)]
pub struct CharacterView;

#[derive(Component)]
struct Locomotion {
    owner: Entity,
    idle: bevy::animation::graph::AnimationNodeIndex,
    walk: bevy::animation::graph::AnimationNodeIndex,
}

impl Plugin for CharacterPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreUpdate, control.in_set(ControlSystems::Character))
            .add_systems(
                Update,
                locomotion.in_set(crate::animation::AnimationControlSystems::Select),
            )
            .add_systems(
                PostUpdate,
                synchronize.before(bevy::transform::TransformSystems::Propagate),
            );
    }
}

pub fn spawn_character(
    commands: &mut Commands,
    assets: &CharacterAssets,
    position: Vec2,
) -> Entity {
    let owner = commands
        .spawn((
            Character,
            Position(position),
            MoveIntent::default(),
            Velocity::default(),
            CharacterView,
            Transform::from_xyz(position.x, 0.02, position.y),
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
            },
        ));
    });
    owner
}

fn control(
    input: Res<PlayerInput>,
    cameras: Query<&OrbitCamera>,
    mut characters: Query<(&LocallyControlled, &mut MoveIntent)>,
) {
    for (controller, mut intent) in &mut characters {
        intent.0 = cameras
            .get(controller.camera)
            .map_or(Vec2::ZERO, |camera| camera.world_direction(input.movement));
    }
}

fn synchronize(mut characters: Query<(&Position, &Velocity, &mut Transform), With<CharacterView>>) {
    for (position, velocity, mut transform) in &mut characters {
        transform.translation = Vec3::new(position.0.x, 0.02, position.0.y);
        if velocity.0.length_squared() > 0.001 {
            transform.rotation = Quat::from_rotation_y(velocity.0.x.atan2(velocity.0.y));
        }
    }
}

fn locomotion(
    characters: Query<&Velocity>,
    mut models: Query<(&Locomotion, &mut AnimationRequest)>,
) {
    for (model, mut request) in &mut models {
        let moving = characters
            .get(model.owner)
            .is_ok_and(|velocity| velocity.0.length_squared() > 0.001);
        let next = AnimationRequest::looping(if moving { model.walk } else { model.idle });
        if *request != next {
            *request = next;
        }
    }
}
