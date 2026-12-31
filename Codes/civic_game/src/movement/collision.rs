use crate::{AreaBox, AreaCapsule, AreaCollider, AreaSphere};
use avian3d::{collision::collider::contact_query, prelude::Collider};
use bevy::prelude::*;

pub(crate) const BODY_HEIGHT: f32 = 1.81;
const EPSILON: f32 = 1e-5;

impl AreaCapsule {
    fn may_intersect(&self, feet: Vec3, delta: Vec3, radius: f32) -> bool {
        let bounds = self.bounds_box();
        let body = Vec3::new(radius, BODY_HEIGHT * 0.5, radius);
        let relative = feet + Vec3::Y * body.y - bounds.center;
        !(relative.abs() - delta.abs())
            .cmpgt(bounds.bounds() + body)
            .any()
    }

    pub fn separates(&self, feet: Vec3, target: Vec3) -> bool {
        let bounds = self.bounds_box();
        if bounds.bounds().y < BODY_HEIGHT * 0.55 {
            return false;
        }
        self.sweep(feet, target.with_y(feet.y) - feet, 0.).is_some()
    }

    pub fn blocks(&self, feet: Vec3, radius: f32) -> bool {
        if !self.may_intersect(feet, Vec3::ZERO, radius) {
            return false;
        }
        let capsule = Collider::capsule_endpoints(self.radius, self.a, self.b);
        let body = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
        contact_query::intersection_test(
            &capsule,
            Vec3::ZERO,
            Quat::IDENTITY,
            &body,
            feet + Vec3::Y * BODY_HEIGHT * 0.5,
            Quat::IDENTITY,
        )
        .unwrap_or(true)
    }

    fn sweep(&self, feet: Vec3, delta: Vec3, radius: f32) -> Option<(f32, Vec3)> {
        if !self.may_intersect(feet, delta, radius) {
            return None;
        }
        let capsule = Collider::capsule_endpoints(self.radius, self.a, self.b);
        let body = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
        contact_query::time_of_impact(
            &capsule,
            Vec3::ZERO,
            Quat::IDENTITY,
            Vec3::ZERO,
            &body,
            feet + Vec3::Y * BODY_HEIGHT * 0.5,
            Quat::IDENTITY,
            delta,
            1.,
        )
        .ok()
        .flatten()
        .filter(|hit| hit.time_of_impact > EPSILON || delta.dot(hit.normal1) < 0.)
        .map(|hit| (hit.time_of_impact, hit.normal1))
    }
}

impl AreaSphere {
    pub fn blocks(&self, feet: Vec3, radius: f32) -> bool {
        let sphere = Collider::sphere(self.radius);
        let body = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
        contact_query::intersection_test(
            &sphere,
            self.center,
            Quat::IDENTITY,
            &body,
            feet + Vec3::Y * BODY_HEIGHT * 0.5,
            Quat::IDENTITY,
        )
        .unwrap_or(true)
    }

    pub fn separates(&self, feet: Vec3, target: Vec3) -> bool {
        if self.radius < BODY_HEIGHT * 0.55 {
            return false;
        }
        self.sweep(feet, target.with_y(feet.y) - feet, 0.).is_some()
    }

    fn sweep(&self, feet: Vec3, delta: Vec3, radius: f32) -> Option<(f32, Vec3)> {
        let body_half = Vec3::new(radius, BODY_HEIGHT * 0.5, radius);
        let relative = feet + Vec3::Y * body_half.y - self.center;
        if (relative.abs() - delta.abs())
            .cmpgt(Vec3::splat(self.radius) + body_half)
            .any()
        {
            return None;
        }
        let sphere = Collider::sphere(self.radius);
        let body = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
        contact_query::time_of_impact(
            &sphere,
            self.center,
            Quat::IDENTITY,
            Vec3::ZERO,
            &body,
            feet + Vec3::Y * BODY_HEIGHT * 0.5,
            Quat::IDENTITY,
            delta,
            1.,
        )
        .ok()
        .flatten()
        .filter(|hit| hit.time_of_impact > EPSILON || delta.dot(hit.normal1) < 0.)
        .map(|hit| (hit.time_of_impact, hit.normal1))
    }
}

impl AreaBox {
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

    // Build the affine box as an Avian convex collider, preserving parent shear.
    fn sweep(&self, feet: Vec3, delta: Vec3, radius: f32) -> Option<(f32, Vec3)> {
        let body = Vec3::new(radius, BODY_HEIGHT * 0.5, radius);
        let relative = feet + Vec3::Y * body.y - self.center;
        let bounds = self.bounds() + body;
        if (relative.abs() - delta.abs()).cmpge(bounds).any() {
            return None;
        }
        let mut vertices = Vec::with_capacity(8);
        for x in [-1., 1.] {
            for y in [-1., 1.] {
                for z in [-1., 1.] {
                    vertices.push(self.half_axes * Vec3::new(x, y, z));
                }
            }
        }
        let collider = Collider::convex_hull(&vertices)?;
        let character = Collider::cuboid(radius * 2., BODY_HEIGHT, radius * 2.);
        let character_pos = feet + Vec3::Y * body.y;
        if delta == Vec3::ZERO {
            let contact = contact_query::contact(
                &collider,
                self.center,
                Quat::IDENTITY,
                &character,
                character_pos,
                Quat::IDENTITY,
                0.,
            )
            .ok()
            .flatten()?;
            return (contact.penetration > EPSILON).then_some((0., contact.local_normal1));
        }
        contact_query::time_of_impact(
            &collider,
            self.center,
            Quat::IDENTITY,
            Vec3::ZERO,
            &character,
            character_pos,
            Quat::IDENTITY,
            delta,
            1.,
        )
        .ok()
        .flatten()
        .filter(|hit| hit.time_of_impact > EPSILON || delta.dot(hit.normal1) < 0.)
        .map(|hit| (hit.time_of_impact, hit.normal1))
    }
}

pub(super) fn move_with_shapes<'a>(
    mut position: Vec3,
    delta: Vec3,
    radius: f32,
    colliders: impl IntoIterator<Item = &'a AreaCollider> + Clone,
) -> Vec3 {
    let mut remaining = delta;
    for _ in 0..4 {
        if remaining.length_squared() < 1e-12 {
            break;
        }
        let hit = colliders
            .clone()
            .into_iter()
            .filter_map(|solid| match solid {
                AreaCollider::Box(shape) => shape.sweep(position, remaining, radius),
                AreaCollider::Capsule(shape) => shape.sweep(position, remaining, radius),
                AreaCollider::Sphere(shape) => shape.sweep(position, remaining, radius),
            })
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
