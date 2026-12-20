use super::*;

use crate::{AreaObstacle, AreaObstacles, Character, PlayableArea, Position};
use bevy::prelude::*;

pub(super) fn move_characters(
    time: Res<Time<Fixed>>,
    area: Res<PlayableArea>,
    obstacles: Res<AreaObstacles>,
    scene_obstacles: Query<&AreaObstacle>,
    settings: Res<MovementSettings>,
    mut characters: Query<(&mut Position, &MoveIntent, &RunIntent, &mut Velocity), With<Character>>,
) {
    let limit = (area.half_size - Vec2::splat(area.clearance_radius)).max(Vec2::ZERO);
    for (mut position, intent, run, mut velocity) in &mut characters {
        let previous = position.0;
        let speed = if run.0 {
            settings.run_speed
        } else {
            settings.walk_speed
        };
        let delta = intent.0.clamp_length_max(1.0) * speed * time.delta_secs();
        position.0 = move_with_obstacles(
            previous,
            delta,
            limit,
            area.clearance_radius,
            obstacles.0.iter().chain(&scene_obstacles),
        );
        velocity.0 = (position.0 - previous) / time.delta_secs().max(f32::EPSILON);
    }
}
