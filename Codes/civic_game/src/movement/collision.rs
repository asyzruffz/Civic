use crate::AreaObstacle;
use bevy::prelude::*;

pub(super) fn move_with_obstacles<'a>(
    mut position: Vec2,
    delta: Vec2,
    limit: Vec2,
    radius: f32,
    obstacles: impl IntoIterator<Item = &'a AreaObstacle> + Clone,
) -> Vec2 {
    // Sweep each axis against expanded boxes, permitting sliding and preventing tunneling.
    for axis in 0..2 {
        let other = 1 - axis;
        let mut target = (position[axis] + delta[axis]).clamp(-limit[axis], limit[axis]);
        for obstacle in obstacles.clone() {
            let min = obstacle.center - obstacle.half_size - Vec2::splat(radius);
            let max = obstacle.center + obstacle.half_size + Vec2::splat(radius);
            if position[other] <= min[other] || position[other] >= max[other] {
                continue;
            }
            if delta[axis] > 0.0 && position[axis] <= min[axis] && target > min[axis] {
                target = target.min(min[axis]);
            } else if delta[axis] < 0.0 && position[axis] >= max[axis] && target < max[axis] {
                target = target.max(max[axis]);
            }
        }
        position[axis] = target;
    }
    position
}
