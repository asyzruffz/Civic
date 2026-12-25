//! Presentation data shared by the client and the editor, scoped to one asset root.
use bevy::prelude::*;
use civic_game::{AssetManifest, SceneLanding, SolidBox, VisualKey, valid_asset_path, valid_key};
use serde::Deserialize;
use serde_json::from_str as json_from_str;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Resource, Default)]
pub struct VisualCatalog {
    definitions: BTreeMap<String, VisualDefinition>,
    root: PathBuf,
    error: Option<String>,
}

impl VisualCatalog {
    /// Resolve includes once, before replacing the current editor catalog.
    pub fn load(root: &Path) -> Result<Self, String> {
        let Some(manifest) = AssetManifest::discover(root)? else {
            return Ok(Self::default());
        };
        if !manifest.entries().contains_key("visuals") {
            return Ok(Self::default());
        }
        let path = manifest.path("visuals")?;
        let text =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut catalog = Self::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        catalog.root = root.to_owned();
        Ok(catalog)
    }

    pub(crate) fn open(root: &Path) -> Self {
        Self::load(root).unwrap_or_else(|error| {
            error!("{error}");
            Self {
                error: Some(error),
                ..default()
            }
        })
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.definitions.keys().map(String::as_str)
    }

    pub fn contains(&self, key: &str) -> bool {
        self.definitions.contains_key(key)
    }

    /// Verify the referenced model on disk for editor validation without loading the entire library.
    pub fn validate_entity(&self, entity: EntityRef<'_>) -> Result<(), String> {
        if let Some(key) = entity.get::<VisualKey>() {
            let definition =
                self.resolve(key, entity.get::<SolidBox>(), entity.get::<SceneLanding>())?;
            if let VisualDefinition::Character {
                skin: Some(path), ..
            } = definition
                && !self.root.join(path).is_file()
            {
                return Err(format!("Missing skin '{path}' for visual '{}'", key.0));
            }
            if let VisualDefinition::Character {
                preview: Some(model),
                ..
            }
            | VisualDefinition::Model { model }
            | VisualDefinition::Composite { model, .. } = definition
                && !self.root.join(&model.path).is_file()
            {
                return Err(format!(
                    "Missing model '{}' for visual '{}'",
                    model.path, key.0
                ));
            }
        }
        Ok(())
    }

    pub(super) fn resolve(
        &self,
        key: &VisualKey,
        shape: Option<&SolidBox>,
        landing: Option<&SceneLanding>,
    ) -> Result<&VisualDefinition, String> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        let definition = self
            .definitions
            .get(&key.0)
            .ok_or_else(|| format!("Unknown visual '{}' in visual catalog", key.0))?;
        match definition {
            VisualDefinition::Landing { .. } if landing.is_none() => {
                Err(format!("Visual '{}' requires SceneLanding", key.0))
            }
            VisualDefinition::Cuboids { primitives, .. }
            | VisualDefinition::Composite { primitives, .. }
                if shape.is_none() && primitives.iter().any(|p| p.size_from_solid != [0.; 3]) =>
            {
                Err(format!("Visual '{}' requires SolidBox", key.0))
            }
            _ => Ok(definition),
        }
    }

    pub(super) fn parse(text: &str) -> Result<Self, String> {
        let mut definitions: BTreeMap<String, VisualDefinition> =
            json_from_str(text).map_err(|e| e.to_string())?;
        let mut additions = BTreeMap::new();
        for (key, definition) in &definitions {
            if !valid_key(key) {
                return Err(format!("Invalid visual key '{key}'"));
            }
            definition.validate().map_err(|e| format!("{key}: {e}"))?;
            if let VisualDefinition::Cuboids { includes, .. }
            | VisualDefinition::Composite { includes, .. } = definition
                && !includes.is_empty()
            {
                let mut primitives = Vec::new();
                expand(&definitions, includes, &mut vec![key], &mut primitives)?;
                additions.insert(key.clone(), primitives);
            }
        }
        for (key, extra) in additions {
            if let Some(
                VisualDefinition::Cuboids { primitives, .. }
                | VisualDefinition::Composite { primitives, .. },
            ) = definitions.get_mut(&key)
            {
                primitives.extend(extra);
            }
        }
        Ok(Self {
            definitions,
            ..default()
        })
    }
}

fn expand<'a>(
    definitions: &'a BTreeMap<String, VisualDefinition>,
    includes: &'a [String],
    path: &mut Vec<&'a str>,
    output: &mut Vec<Primitive>,
) -> Result<(), String> {
    for key in includes {
        let Some(VisualDefinition::Cuboids {
            primitives,
            includes,
        }) = definitions.get(key)
        else {
            return Err(format!(
                "{}: expected a cuboid visual for include '{key}'",
                path.join(" → ")
            ));
        };
        if path.contains(&key.as_str()) {
            return Err(format!(
                "Visual include cycle: {} → {key}",
                path.join(" → ")
            ));
        }
        if path.len() >= 32 || output.len() + primitives.len() > 16_384 {
            return Err(format!("Too many visual includes in {}", path[0]));
        }
        path.push(key);
        output.extend_from_slice(primitives);
        expand(definitions, includes, path, output)?;
        path.pop();
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(tag = "behavior", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum VisualDefinition {
    Character {
        preview: Option<ModelDefinition>,
        skin: Option<String>,
    },
    Landing {
        color: [f32; 3],
    },
    Model {
        model: ModelDefinition,
    },
    Cuboids {
        #[serde(default)]
        primitives: Vec<Primitive>,
        #[serde(default)]
        includes: Vec<String>,
    },
    Composite {
        model: ModelDefinition,
        #[serde(default)]
        ground_offset: bool,
        #[serde(default)]
        primitives: Vec<Primitive>,
        #[serde(default)]
        includes: Vec<String>,
    },
}

impl VisualDefinition {
    fn validate(&self) -> Result<(), String> {
        match self {
            Self::Character { preview, skin } => {
                if let Some(model) = preview {
                    model.validate()?;
                }
                if let Some(path) = skin
                    && (!valid_asset_path(path) || !path.ends_with(".png"))
                {
                    return Err(format!("Expected a relative PNG skin path, got '{path}'"));
                }
            }
            Self::Model { model } | Self::Composite { model, .. } => model.validate()?,
            Self::Landing { color } if !valid_color(color) => {
                return Err("Invalid landing color".into());
            }
            Self::Cuboids {
                primitives,
                includes,
            } if primitives.is_empty() && includes.is_empty() => {
                return Err("Cuboids need at least one primitive or include".into());
            }
            _ => {}
        }
        if let Self::Cuboids { primitives, .. } | Self::Composite { primitives, .. } = self {
            for (index, primitive) in primitives.iter().enumerate() {
                if !primitive.valid() {
                    return Err(format!(
                        "Invalid size, coordinates or color in primitive {index}"
                    ));
                }
            }
        }
        Ok(())
    }
}

fn valid_color(color: &[f32; 3]) -> bool {
    color.iter().all(|channel| (0.0..=1.0).contains(channel))
}

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Primitive {
    pub(super) position: [f32; 3],
    pub(super) size: [f32; 3],
    pub(super) color: [f32; 3],
    #[serde(default)]
    pub(super) size_from_solid: [f32; 3],
}

impl Primitive {
    fn valid(&self) -> bool {
        valid_color(&self.color)
            && Vec3::from_array(self.position).is_finite()
            && (0..3).all(|axis| {
                let sizes = [self.size[axis], self.size_from_solid[axis]];
                sizes.iter().all(|s| s.is_finite() && *s >= 0.) && sizes != [0.; 2]
            })
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ModelDefinition {
    pub(super) path: String,
    #[serde(default)]
    pub(super) scene: usize,
    pub(super) scale: f32,
    #[serde(default)]
    pub(super) offset: [f32; 3],
    #[serde(default)]
    pub(super) ground: bool,
    #[serde(default)]
    pub(super) occluder: bool,
}

impl ModelDefinition {
    fn validate(&self) -> Result<(), String> {
        if !valid_asset_path(&self.path)
            || !(self.path.ends_with(".glb") || self.path.ends_with(".gltf"))
        {
            return Err(format!(
                "Expected a relative glTF model path, got '{}'",
                self.path
            ));
        }
        if !(self.scale.is_finite() && self.scale > 0. && Vec3::from_array(self.offset).is_finite())
        {
            return Err("Invalid model scale or offset".into());
        }
        Ok(())
    }
}
