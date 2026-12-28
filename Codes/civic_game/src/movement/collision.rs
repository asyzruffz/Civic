use crate::AreaObstacle;
use bevy::prelude::*;

pub(crate) const BODY_HEIGHT: f32 = 1.81;
const EPSILON: f32 = 1e-5;

impl AreaObstacle {
    /// Test the same upright character volume used by movement at rest.
    pub fn blocks(&self, feet: Vec3, radius: f32) -> bool {
        self.sweep(feet, Vec3::ZERO, radius).is_some()
    }

    /// A partition cuts off a nearby workstation. Counters, other residents
    /// and the workstation's own pedestal still allow handoffs.
    pub fn separates(&self, feet: Vec3, target: Vec3) -> bool {
        let half = self.bounds();
        if half.y < BODY_HEIGHT * 0.55
            || (feet - self.center)
                .abs()
                .cmpgt(half + (target - feet).abs() + Vec3::Y * BODY_HEIGHT)
                .any()
        {
            return false;
        }
        let end = target.with_y(feet.y);
        self.sweep(feet, end - feet, 0.).is_some()
    }

    // Continuous separating-axis test between an upright body and an affine box.
    // Intersect contact intervals on face normals and all pairs of edge directions.
    fn sweep(&self, feet: Vec3, delta: Vec3, radius: f32) -> Option<(f32, Vec3)> {
        let body = Vec3::new(radius, BODY_HEIGHT * 0.5, radius);
        let relative = feet + Vec3::Y * body.y - self.center;
        let bounds = self.bounds() + body;
        if (relative.abs() - delta.abs()).cmpge(bounds).any() {
            return None;
        }
        let edges = [
            self.half_axes.x_axis,
            self.half_axes.y_axis,
            self.half_axes.z_axis,
        ];
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let mut enter = f32::NEG_INFINITY;
        let mut exit = 1.0_f32;
        let mut normal = Vec3::ZERO;
        for axis in axes
            .into_iter()
            .chain((0..3).map(|i| edges[i].cross(edges[(i + 1) % 3])))
            .chain(
                axes.into_iter()
                    .flat_map(|axis| edges.map(|edge| axis.cross(edge))),
            )
        {
            let Some(axis) = axis.try_normalize() else {
                continue;
            };
            let extent =
                axis.abs().dot(body) + (self.half_axes.transpose() * axis).abs().element_sum();
            let distance = relative.dot(axis);
            let speed = delta.dot(axis);
            if speed.abs() < EPSILON {
                if distance.abs() >= extent - EPSILON {
                    return None;
                }
                continue;
            }
            let a = (-extent - distance) / speed;
            let b = (extent - distance) / speed;
            if a.min(b) > enter {
                enter = a.min(b);
                normal = -axis * speed.signum();
            }
            exit = exit.min(a.max(b));
            if enter >= exit || exit <= 0. {
                return None;
            }
        }
        if enter < 0. && delta != Vec3::ZERO {
            // Allow escape from a pre-existing penetration, including at spawn.
            if enter * delta.length() < -EPSILON {
                return None;
            }
        }
        Some((enter.max(0.), normal))
    }
}

pub(super) fn move_with_obstacles<'a>(
    mut position: Vec3,
    delta: Vec3,
    radius: f32,
    obstacles: impl IntoIterator<Item = &'a AreaObstacle> + Clone,
) -> Vec3 {
    let mut remaining = delta;
    for _ in 0..4 {
        if remaining.length_squared() < 1e-12 {
            break;
        }
        let hit = obstacles
            .clone()
            .into_iter()
            .filter_map(|solid| solid.sweep(position, remaining, radius))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((time, normal)) = hit else {
            position += remaining;
            break;
        };
        position += remaining * time;
        remaining *= 1. - time;
        remaining -= normal * remaining.dot(normal);
    }
    position
}
