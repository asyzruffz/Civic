use crate::AreaObstacle;
use bevy::prelude::*;

pub const SCENE_VERSION: u32 = 1;

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneInfo {
    pub key: String,
    pub version: u32,
    pub kind: SceneKind,
}

#[derive(Reflect, Debug, Clone, Copy)]
#[type_path = "civic::scene"]
pub enum SceneKind {
    District { half_size: Vec2 },
    Micro,
}

/// Stable within a single document, independent of Bevy's numeric entity keys.
#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct LocalId(pub String);

#[derive(Component, Reflect, Debug, Default, Clone, Copy, PartialEq)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct Placement {
    pub x: f32,
    pub z: f32,
    /// Positive quarter turns about +Y in the XZ plane.
    pub quarter_turns: u8,
}

impl Placement {
    pub fn position(self) -> Vec2 {
        Vec2::new(self.x, self.z)
    }

    pub fn rotate(self, point: Vec2) -> Vec2 {
        match self.quarter_turns % 4 {
            0 => point,
            1 => Vec2::new(point.y, -point.x),
            2 => -point,
            _ => Vec2::new(-point.y, point.x),
        }
    }

    pub fn compose(self, local: Self) -> Self {
        let position = self.position() + self.rotate(local.position());
        Self {
            x: position.x,
            z: position.y,
            quarter_turns: self.quarter_turns.wrapping_add(local.quarter_turns) % 4,
        }
    }

    pub(super) fn valid(self) -> bool {
        self.position().is_finite() && self.quarter_turns < 4
    }
}

#[derive(Component, Reflect, Debug, Clone)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneRef {
    pub key: String,
}

#[derive(Component, Reflect, Debug, Clone, Copy)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SolidBox {
    pub offset: Vec2,
    pub half_size: Vec2,
}

impl SolidBox {
    pub fn obstacle(self, pose: Placement) -> AreaObstacle {
        AreaObstacle {
            center: pose.position() + pose.rotate(self.offset),
            half_size: pose.rotate(self.half_size).abs(),
        }
    }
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

impl std::fmt::Display for SceneError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)
    }
}

impl std::error::Error for SceneError {}

pub(super) fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}
