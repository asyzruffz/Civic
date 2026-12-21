//! Shared scene definitions used by simulation and presentation.

mod agreement;
mod composition;
mod definition;
mod generation;
mod generation_graph;
mod instance;
mod loading;
pub mod market;
mod schedule;
mod serialization;

pub use agreement::{SceneContent, SceneGenerated};
pub use composition::{GeneratedPreviewNode, SceneMember};
pub use definition::*;
pub use generation::{
    GeneratedScene, GenerationDiagnostic, GenerationResult, GeneratorCandidate, GeneratorPitch,
    SceneCandidate, SceneGenerator, ScenePitch, SceneRecipe, generate_scenes,
};
pub use generation_graph::{CompiledGenerators, compile_scene_generators, compile_scene_graph};
pub use instance::{ClientSceneEntity, SceneInstance, ScenePose, select_scene_spawn};
pub use loading::{SceneCatalog, SceneInstanceMode, SceneRequest};
pub use schedule::SceneLoadingSet;
pub use serialization::{SceneDocument, SceneSchema};

use bevy::{prelude::*, world_serialization::WorldSerializationPlugin};

/// Scene selected for a new session.
pub fn default_scene_key() -> &'static str {
    include_str!("../../../../Assets/Scenes/default-location.txt").trim()
}

/// Install after Bevy's asset plugin. Works with both MinimalPlugins and DefaultPlugins.
pub struct CivicScenePlugin;

impl Plugin for CivicScenePlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<WorldSerializationPlugin>() {
            app.add_plugins(WorldSerializationPlugin);
        }
        let schema = SceneSchema::register(app);
        app.insert_resource(schema)
            .init_resource::<SceneCatalog>()
            .init_resource::<SceneContent>()
            .init_resource::<SceneGenerated>()
            .init_resource::<agreement::CatalogHandles>()
            .add_systems(
                PreUpdate,
                (
                    agreement::fingerprint,
                    loading::advance.run_if(any_with_component::<SceneRequest>),
                )
                    .chain()
                    .in_set(SceneLoadingSet),
            );
    }
}
