#[cfg(test)]
mod tests;

use bevy::prelude::*;

/// World-space parallelepiped. The columns are transformed half edges, including shear.
#[derive(Clone, Copy, Debug)]
pub struct AreaBox {
    pub center: Vec3,
    pub half_axes: Mat3,
}

impl AreaBox {
    pub fn axis_aligned(center: Vec3, half_size: Vec3) -> Self {
        Self {
            center,
            half_axes: Mat3::from_diagonal(half_size),
        }
    }

    pub fn bounds(&self) -> Vec3 {
        self.half_axes.abs() * Vec3::ONE
    }
}

/// A world-space capsule represented by its central line segment and radius.
#[derive(Clone, Copy, Debug)]
pub struct AreaCapsule {
    pub a: Vec3,
    pub b: Vec3,
    pub radius: f32,
}

/// World-space sphere.
#[derive(Clone, Copy, Debug)]
pub struct AreaSphere {
    pub center: Vec3,
    pub radius: f32,
}

impl AreaSphere {
    pub fn bounds_box(self) -> AreaBox {
        AreaBox::axis_aligned(self.center, Vec3::splat(self.radius))
    }
}

/// Runtime component for every area collision shape.
#[derive(Component, Clone, Copy, Debug)]
pub enum AreaCollider {
    Box(AreaBox),
    Capsule(AreaCapsule),
    Sphere(AreaSphere),
}

impl AreaCollider {
    pub fn bounds_box(self) -> AreaBox {
        match self {
            Self::Box(shape) => shape,
            Self::Capsule(shape) => shape.bounds_box(),
            Self::Sphere(shape) => shape.bounds_box(),
        }
    }

    pub fn blocks(self, feet: Vec3, radius: f32) -> bool {
        match self {
            Self::Box(shape) => shape.blocks(feet, radius),
            Self::Capsule(shape) => shape.blocks(feet, radius),
            Self::Sphere(shape) => shape.blocks(feet, radius),
        }
    }

    pub fn separates(self, feet: Vec3, target: Vec3) -> bool {
        match self {
            Self::Box(shape) => shape.separates(feet, target),
            Self::Capsule(shape) => shape.separates(feet, target),
            Self::Sphere(shape) => shape.separates(feet, target),
        }
    }
}

impl AreaCapsule {
    pub fn bounds_box(self) -> AreaBox {
        AreaBox::axis_aligned(
            (self.a + self.b) * 0.5,
            (self.b - self.a).abs() * 0.5 + Vec3::splat(self.radius),
        )
    }
}

/// Raised landing with a straight ramp approaching from positive Z.
#[derive(Clone, Copy, Debug)]
pub struct RaisedLanding {
    pub half_width: f32,
    pub back_z: f32,
    pub platform_front_z: f32,
    pub ramp_end_z: f32,
    pub height: f32,
}

impl RaisedLanding {
    pub fn height_at(&self, position: Vec3) -> f32 {
        if position.x.abs() > self.half_width
            || position.z < self.back_z
            || position.z > self.ramp_end_z
        {
            return 0.0;
        }
        if position.z <= self.platform_front_z {
            return self.height;
        }
        self.height * (self.ramp_end_z - position.z) / (self.ramp_end_z - self.platform_front_z)
    }
}

/// An authored landing and its scene transform.
#[derive(Component, Clone, Copy, Debug)]
pub struct WorldLanding {
    pub landing: RaisedLanding,
    pub pose: GlobalTransform,
}

impl WorldLanding {
    pub fn height_at(&self, position: Vec3) -> Option<f32> {
        let inv = self.pose.affine().inverse();
        let origin = inv.transform_point3(Vec3::new(position.x, 0., position.z));
        let direction = inv.transform_vector3(Vec3::Y);
        let mut best = None;
        let landing = self.landing;
        for ramp in [false, true] {
            let slope = if ramp {
                -landing.height / (landing.ramp_end_z - landing.platform_front_z)
            } else {
                0.
            };
            let intercept = if ramp {
                landing.height * landing.ramp_end_z
                    / (landing.ramp_end_z - landing.platform_front_z)
            } else {
                landing.height
            };
            let den = direction.y - slope * direction.z;
            if den.abs() < 1e-6 {
                continue;
            }
            let y = (slope * origin.z + intercept - origin.y) / den;
            let local = origin + direction * y;
            let inside = local.x.abs() <= landing.half_width
                && if ramp {
                    local.z >= landing.platform_front_z && local.z <= landing.ramp_end_z
                } else {
                    local.z >= landing.back_z && local.z <= landing.platform_front_z
                };
            if inside && y.is_finite() {
                best = Some(best.map_or(y, |v: f32| v.max(y)));
            }
        }
        best
    }
}

/// Walkable ground heights in the active area.
#[derive(Resource, Default)]
pub struct Terrain(pub Vec<RaisedLanding>);

impl Terrain {
    pub fn height_at(&self, position: Vec3) -> f32 {
        self.0
            .iter()
            .map(|surface| surface.height_at(position))
            .fold(0.0, f32::max)
    }
}

/// Horizontal body clearance shared by movement, spawning and placement checks.
#[derive(Resource)]
pub struct CharacterCollision {
    pub clearance_radius: f32,
}

impl Default for CharacterCollision {
    fn default() -> Self {
        Self {
            clearance_radius: 0.85,
        }
    }
}
