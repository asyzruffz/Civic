#[derive(serde::Deserialize)]
pub(super) struct VisualDefinition {
    pub(super) behavior: String,
    pub(super) color: Option<[f32; 3]>,
    pub(super) model: Option<ModelDefinition>,
    #[serde(default)]
    pub(super) primitives: Vec<Primitive>,
    #[serde(default)]
    pub(super) ground_offset: bool,
    #[serde(default)]
    pub(super) includes: Vec<String>,
}

#[derive(serde::Deserialize)]
pub(super) struct Primitive {
    pub(super) position: [f32; 3],
    pub(super) size: [f32; 3],
    pub(super) color: [f32; 3],
    #[serde(default)]
    pub(super) position_from_bounds: [f32; 3],
    #[serde(default)]
    pub(super) size_from_bounds: [f32; 3],
    #[serde(default)]
    pub(super) size_from_solid: [f32; 3],
}

#[derive(serde::Deserialize)]
pub(super) struct ModelDefinition {
    pub(super) path: String,
    pub(super) scale: f32,
    pub(super) offset: [f32; 3],
    pub(super) ground: bool,
    pub(super) occluder: bool,
}

pub(super) fn definitions() -> &'static std::collections::HashMap<String, VisualDefinition> {
    static DEFINITIONS: std::sync::OnceLock<std::collections::HashMap<String, VisualDefinition>> =
        std::sync::OnceLock::new();
    DEFINITIONS.get_or_init(|| {
        serde_json::from_str(include_str!("../../../../../Assets/Scenes/visuals.json"))
            .expect("valid bundled visual definitions")
    })
}
