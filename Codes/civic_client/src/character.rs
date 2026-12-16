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
use civic_game::{Character, MoveIntent, Position, RunIntent, Terrain, Velocity};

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
    run: bevy::animation::graph::AnimationNodeIndex,
}

/// World speed represented by each locomotion clip at playback rate 1.
#[derive(Resource)]
pub struct AnimationSpeedSettings {
    pub walk_reference: f32,
    pub run_reference: f32,
}

impl Default for AnimationSpeedSettings {
    fn default() -> Self {
        Self {
            walk_reference: 2.0,
            run_reference: 6.0,
        }
    }
}

impl Plugin for CharacterPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationSpeedSettings>()
            .add_systems(PreUpdate, control.in_set(ControlSystems::Character))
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
                run: assets.run,
            },
        ));
    });
    owner
}

fn control(
    input: Res<PlayerInput>,
    cameras: Query<&OrbitCamera>,
    mut characters: Query<(&LocallyControlled, &mut MoveIntent, &mut RunIntent)>,
) {
    for (controller, mut intent, mut run) in &mut characters {
        intent.0 = cameras
            .get(controller.camera)
            .map_or(Vec2::ZERO, |camera| camera.world_direction(input.movement));
        run.0 = input.run;
    }
}

fn synchronize(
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

fn locomotion(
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
            next.speed = speed
                / if run.0 {
                    settings.run_reference
                } else {
                    settings.walk_reference
                };
        }
        if *request != next {
            *request = next;
        }
    }
}
