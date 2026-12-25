use civic_game::{Profession, valid_asset_path};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct GltfPart {
    pub path: String,
    pub index: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CharacterDefinition {
    pub model: GltfPart,
    pub scale: f32,
    pub skeleton_root: String,
    pub idle: GltfPart,
    pub walk: GltfPart,
    pub run: GltfPart,
    #[serde(default)]
    pub outfits: BTreeMap<Profession, String>,
}

impl CharacterDefinition {
    pub fn validate(&self) -> Result<(), String> {
        if !self.scale.is_finite() || self.scale <= 0. || self.skeleton_root.trim().is_empty() {
            return Err("Invalid character scale or skeleton root".into());
        }
        for part in [&self.model, &self.idle, &self.walk, &self.run] {
            if !valid_asset_path(&part.path)
                || !(part.path.ends_with(".glb") || part.path.ends_with(".gltf"))
            {
                return Err(format!("Invalid character glTF path '{}'", part.path));
            }
        }
        for (role, path) in &self.outfits {
            if !valid_asset_path(path) || !path.ends_with(".png") {
                return Err(format!("Invalid outfit for {role:?}: '{path}'"));
            }
        }
        Ok(())
    }
}
