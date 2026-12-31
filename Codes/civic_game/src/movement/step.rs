use super::*;
use crate::physics::BODY_HEIGHT;
use crate::{Character, CharacterCollision, Facing, Position, Terrain, WorldLanding};
use avian3d::prelude::{
    Collider, MoveAndSlide, MoveAndSlideConfig, MoveAndSlideHitResponse, SpatialQueryFilter,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use std::time::Duration;

#[derive(SystemParam)]
pub(super) struct Ground<'w, 's> {
    terrain: Res<'w, Terrain>,
    scene_terrain: Query<'w, 's, &'static WorldLanding>,
}

pub(super) fn move_characters(
    time: Res<Time<Fixed>>,
    body: Res<CharacterCollision>,
    controller: MoveAndSlide,
    settings: Res<MovementSettings>,
    Ground {
        terrain,
        scene_terrain,
    }: Ground,
    mut characters: Query<(&mut Position, &MoveIntent, &RunIntent, &mut Velocity), With<Character>>,
) {
    for (mut position, intent, run, mut velocity) in &mut characters {
        let previous = position.0;
        let speed = if run.0 {
            settings.run_speed
        } else {
            settings.walk_speed
        };
        let dt = time.delta_secs();
        if dt <= 0. {
            continue;
        }
        // Feet follow the terrain. Gravity and solid surfaces determine vertical
        // travel, so a network movement sample cannot lift a player through a ceiling.
        let direction = Vec3::new(intent.0.x, 0., intent.0.z).clamp_length_max(1.);
        let stride = direction * speed * dt;
        let steps = (stride.length() / 0.2).ceil().clamp(1., 256.) as usize;
        let mut fall = velocity.0.y.min(0.);
        let mut feet = previous;
        for _ in 0..steps {
            let mut motion = stride / steps as f32;
            let reachable_height = feet.y + 0.2;
            let height = |p| {
                scene_terrain
                    .iter()
                    .filter_map(|v| v.height_at(p))
                    .filter(|height| *height <= reachable_height)
                    .fold(terrain.height_at(p), f32::max)
            };
            let floor = height(feet);
            let next_floor = height(feet + motion);
            if feet.y <= floor + 1e-4 {
                motion.y = next_floor - feet.y;
                fall = 0.;
            }
            let moved = move_with_shapes(&controller, feet, motion, body.clearance_radius);
            let ground = height(moved);
            if moved.y + 1e-4 < ground && next_floor > floor {
                break;
            }
            feet = moved;
            let step = dt / steps as f32;
            fall -= 9.81 * step;
            let drop = (fall * step).max(ground - feet.y);
            feet = move_with_shapes(&controller, feet, Vec3::Y * drop, body.clearance_radius);
        }
        position.0 = feet;
        velocity.0 = (feet - previous) / dt;
    }
}

pub(super) fn move_with_shapes(
    controller: &MoveAndSlide,
    position: Vec3,
    delta: Vec3,
    radius: f32,
) -> Vec3 {
    let shape = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
    let config = MoveAndSlideConfig {
        skin_width: 0.,
        ..default()
    };
    controller
        .move_and_slide(
            &shape,
            position + Vec3::Y * BODY_HEIGHT * 0.5,
            Quat::IDENTITY,
            delta,
            Duration::from_secs(1),
            &config,
            &SpatialQueryFilter::default(),
            |_| MoveAndSlideHitResponse::Accept,
        )
        .position
        - Vec3::Y * BODY_HEIGHT * 0.5
}

/// Face the resolved travel direction, or the requested direction when blocked.
pub(super) fn resolve_facing(
    mut characters: Query<(&MoveIntent, &Velocity, &mut Facing), With<Character>>,
) {
    for (intent, velocity, mut facing) in &mut characters {
        let movement = velocity.0.xz();
        let direction = if movement.length_squared() > 0.001 {
            movement
        } else {
            intent.0.xz()
        };
        if direction.length_squared() > 0.001 {
            let direction = direction.normalize();
            facing.0 = Vec3::new(direction.x, 0.0, direction.y);
        }
    }
}
