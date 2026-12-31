//! Separating axes for arbitrary transformed boxes, including inherited shear.
use bevy::prelude::*;
use civic_game::AreaObstacle;

const CONTACT: f32 = 0.001;

pub(super) fn intersection(a: AreaObstacle, b: AreaObstacle) -> Option<Vec3> {
    let lo = (a.center - a.bounds()).max(b.center - b.bounds());
    let hi = (a.center + a.bounds()).min(b.center + b.bounds());
    if (hi - lo).min_element() <= CONTACT {
        return None;
    }
    let separated = |axis: Vec3| {
        let Some(n) = axis.try_normalize() else {
            return false;
        };
        let radius = |shape: AreaObstacle| (shape.half_axes.transpose() * n).abs().element_sum();
        (a.center - b.center).dot(n).abs() + CONTACT >= radius(a) + radius(b)
    };
    for i in 0..3 {
        for axes in [a.half_axes, b.half_axes] {
            if separated(axes.col(i).cross(axes.col((i + 1) % 3))) {
                return None;
            }
        }
        for j in 0..3 {
            if separated(a.half_axes.col(i).cross(b.half_axes.col(j))) {
                return None;
            }
        }
    }
    Some((lo + hi) * 0.5)
}
