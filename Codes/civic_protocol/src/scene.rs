use bevy::prelude::{Entity, World};
use civic_game::SceneInstance;
use serde::{Deserialize, Serialize};

/// A server-owned dynamic scene, expressed relative to the session root.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ScenePlacement {
    pub slot: String,
    pub key: String,
    pub translation: [f32; 3],
    pub rotation_degrees: [f32; 3],
    pub scale: [f32; 3],
    pub seed: Option<u64>,
    pub footprints: Vec<SceneFootprint>,
    pub generated: Vec<GeneratedChoice>,
}

/// An authoritative generated link, addressed inside its owning scene instance.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GeneratedChoice {
    pub path: String,
    pub key: String,
    pub translation: [f32; 3],
    pub rotation_degrees: [f32; 3],
    pub scale: [f32; 3],
}

/// Conservative world-space bounds of an authoritative collision shape.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SceneFootprint {
    pub center: [f32; 3],
    pub half_size: [f32; 3],
}

/// Complete authoritative dynamic scene state for the current connection.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SceneSnapshot {
    pub revision: u64,
    pub root_key: String,
    pub content: [u8; 32],
    pub generated: Vec<GeneratedChoice>,
    pub placements: Vec<ScenePlacement>,
}

impl GeneratedChoice {
    pub fn capture(world: &World, root: Entity) -> Vec<Self> {
        SceneInstance::generated(world, root)
            .into_iter()
            .map(|(path, key, pose)| GeneratedChoice {
                path,
                key,
                translation: pose.translation.to_array(),
                rotation_degrees: pose.rotation_degrees.to_array(),
                scale: pose.scale.to_array(),
            })
            .collect()
    }
}
