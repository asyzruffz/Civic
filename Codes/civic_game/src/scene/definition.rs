use crate::{AreaBox, AreaCapsule, AreaSphere};
use bevy::prelude::*;
use std::{error::Error as StdError, fmt};

pub const SCENE_VERSION: u32 = 1;

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneInfo {
    pub key: String,
    pub version: u32,
}

/// Stable within a single document, independent of Bevy's numeric entity keys.
#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct LocalId(pub String);

/// Local translation in world units, XYZ angles in degrees and per-axis scale.
#[derive(Component, Reflect, Debug, Clone, Copy, PartialEq)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct Placement {
    pub translation: Vec3,
    pub rotation_degrees: Vec3,
    pub scale: Vec3,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation_degrees: Vec3::ZERO,
            scale: Vec3::ONE,
        }
    }
}

impl Placement {
    pub fn transform(self) -> Transform {
        let a = self.rotation_degrees.map(f32::to_radians);
        Transform {
            translation: self.translation,
            rotation: Quat::from_euler(EulerRot::YXZ, a.y, a.x, a.z),
            scale: self.scale,
        }
    }

    pub(super) fn valid(self) -> bool {
        self.translation.is_finite()
            && self.rotation_degrees.is_finite()
            && self.scale.is_finite()
            && self.scale.abs().min_element() > 0.
    }
}

pub(super) fn valid_pose(pose: GlobalTransform) -> bool {
    let affine = pose.affine();
    affine.is_finite() && affine.matrix3.determinant() != 0. && affine.inverse().is_finite()
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneRef {
    pub key: String,
}

/// Authoring intent for spatial checks, independent of physical collision.
#[derive(Component, Reflect, Debug, Clone, PartialEq, Eq)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct LayoutGuide {
    pub role: LayoutRole,
    pub group: String,
}

#[derive(Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[type_path = "civic::scene"]
pub enum LayoutRole {
    /// A unit volume above the origin. Local X is the longitudinal axis.
    Reserve,
    /// An alignment reference that permits all objects.
    Reference,
    /// This placement and descendants may occupy matching reserved volumes.
    Permit,
    /// Local Z follows the matching volume's long axis or its perpendicular.
    Along,
    Across,
    /// A planning volume for an object without physical collision.
    Footprint,
}

#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SolidBox {
    pub offset: Vec3,
    pub half_size: Vec3,
}

/// A capsule aligned with local Y. `half_segment` excludes the hemispherical ends.
#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SolidCapsule {
    pub offset: Vec3,
    pub radius: f32,
    pub half_segment: f32,
}

/// A sphere in placement-local coordinates.
#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SolidSphere {
    pub offset: Vec3,
    pub radius: f32,
}

impl SolidSphere {
    pub fn obstacle(self, pose: GlobalTransform) -> Option<AreaSphere> {
        let capsule = SolidCapsule {
            offset: self.offset,
            radius: self.radius,
            half_segment: 0.,
        }
        .obstacle(pose)?;
        Some(AreaSphere {
            center: capsule.a,
            radius: capsule.radius,
        })
    }
}

impl SolidCapsule {
    /// Capsules require a uniformly scaled, orthogonal composed transform.
    pub fn obstacle(self, pose: GlobalTransform) -> Option<AreaCapsule> {
        let matrix = Mat3::from(pose.affine().matrix3);
        let [x, y, z] = [matrix.x_axis, matrix.y_axis, matrix.z_axis];
        let scale = x.length();
        if !scale.is_finite()
            || scale <= 0.
            || (y.length() - scale).abs() > scale * 1e-4
            || (z.length() - scale).abs() > scale * 1e-4
            || x.dot(y).abs() > scale * scale * 1e-4
            || y.dot(z).abs() > scale * scale * 1e-4
            || z.dot(x).abs() > scale * scale * 1e-4
        {
            return None;
        }
        let center = pose.transform_point(self.offset);
        let axis = y * self.half_segment;
        let capsule = AreaCapsule {
            a: center - axis,
            b: center + axis,
            radius: self.radius * scale,
        };
        (capsule.a.is_finite() && capsule.b.is_finite() && capsule.radius.is_finite())
            .then_some(capsule)
    }
}

impl SolidBox {
    pub fn obstacle(self, pose: GlobalTransform) -> AreaBox {
        AreaBox {
            center: pose.transform_point(self.offset),
            half_axes: Mat3::from(pose.affine().matrix3) * Mat3::from_diagonal(self.half_size),
        }
    }
}

/// Sightline volume for a model whose physical boxes have a different silhouette.
#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct OcclusionBounds {
    pub offset: Vec3,
    pub half_size: Vec3,
}

/// Two markers share a pair key and have opposite directions.
#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct Doorway {
    pub pair: String,
    pub name: String,
    pub exit: bool,
}

impl Doorway {
    pub const RANGE: f32 = 1.65;
    /// Covers a furnished floor, with room for its farthest corner.
    pub const ROOM_RADIUS: f32 = 36.;
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct VisualKey(pub String);

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct Socket {
    pub kind: String,
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct InteractionPoint {
    pub range: f32,
    pub dialogue: String,
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneDialogue {
    pub range: f32,
    pub speaker: Option<String>,
    pub messages: Vec<String>,
}

#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneLanding {
    pub half_width: f32,
    pub back_z: f32,
    pub platform_front_z: f32,
    pub ramp_end_z: f32,
    pub height: f32,
}

#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct PlayerSpawn;

/// A failed request retains the offending scene path after dropping its handles.
#[derive(Component, Debug, Clone, PartialEq, Eq)]
pub struct SceneError {
    pub path: String,
    pub reason: String,
}

impl SceneError {
    pub(super) fn new(path: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for SceneError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

impl StdError for SceneError {}

pub fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}
