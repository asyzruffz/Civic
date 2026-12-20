use bevy::prelude::*;

/// World-space parallelepiped. The columns are transformed half edges, including shear.
#[derive(Component, Clone, Copy, Debug)]
pub struct AreaObstacle {
    pub center: Vec3,
    pub half_axes: Mat3,
}

impl AreaObstacle {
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

/// Scene-defined obstacles used by the local movement simulation.
#[derive(Resource, Default)]
pub struct AreaObstacles(pub Vec<AreaObstacle>);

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ramp_height_interpolates_and_joins_landing() {
        let ramp = RaisedLanding {
            half_width: 2.6,
            back_z: -9.0,
            platform_front_z: -6.0,
            ramp_end_z: -3.0,
            height: 0.9,
        };
        assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -2.0)), 0.0);
        assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -3.0)), 0.0);
        assert!((ramp.height_at(Vec3::new(0.0, 0., -4.5)) - 0.45).abs() < 0.0001);
        assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -6.0)), 0.9);
        assert_eq!(ramp.height_at(Vec3::new(0.0, 0., -8.0)), 0.9);
        assert_eq!(ramp.height_at(Vec3::new(3.0, 0., -8.0)), 0.0);
    }
}

/// The same area definition drives movement limits and client scenery.
#[derive(Resource)]
pub struct PlayableArea {
    pub half_size: Vec3,
    pub clearance_radius: f32,
}

impl Default for PlayableArea {
    fn default() -> Self {
        Self {
            half_size: Vec3::splat(10.0),
            // Includes the resident's outstretched arms and boundary-wall clearance.
            clearance_radius: 0.85,
        }
    }
}
