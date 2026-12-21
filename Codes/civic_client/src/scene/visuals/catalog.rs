#[derive(serde::Deserialize)]
pub(super) struct VisualDefinition {
    pub(super) behavior: String,
    pub(super) model: Option<ModelDefinition>,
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
