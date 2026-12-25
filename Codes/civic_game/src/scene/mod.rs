//! Shared scene definitions used by simulation and presentation.

mod agreement;
mod catalog;
mod composition;
mod definition;
mod generation;
mod generation_graph;
mod instance;
mod loading;
mod schedule;
mod serialization;
#[cfg(test)]
mod tests;

pub use agreement::{SceneContent, SceneGenerated};
pub use catalog::{SceneCatalog, scene_files};
pub use composition::{GeneratedPreviewNode, SceneMember};
pub use definition::*;
pub use generation::{
    GeneratedScene, GenerationDiagnostic, GenerationResult, GeneratorCandidate, GeneratorPitch,
    SceneCandidate, SceneGenerator, ScenePitch, SceneRecipe, generate_scenes,
};
pub use generation_graph::{CompiledGenerators, compile_scene_generators, compile_scene_graph};
pub use instance::{ClientSceneEntity, SceneInstance, ScenePose, select_scene_spawn};
pub use loading::{SceneInstanceMode, SceneRequest};
pub use schedule::SceneLoadingSet;
pub use serialization::{SceneDocument, SceneSchema};

use crate::AssetRoot;
use bevy::{prelude::*, world_serialization::WorldSerializationPlugin};

/// Serialization and component registration for tools that edit their own documents.
pub struct SceneSchemaPlugin;

impl Plugin for SceneSchemaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AssetRoot>();
        if !app.is_plugin_added::<WorldSerializationPlugin>() {
            app.add_plugins(WorldSerializationPlugin);
        }
        let schema = SceneSchema::register(app);
        app.insert_resource(schema);
    }
}

/// Install after Bevy's asset plugin. A preconfigured catalog takes precedence over discovery.
pub struct CivicScenePlugin;

impl Plugin for CivicScenePlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<SceneSchemaPlugin>() {
            app.add_plugins(SceneSchemaPlugin);
        }
        if !app.world().contains_resource::<SceneCatalog>() {
            match SceneCatalog::load(app.world().resource::<AssetRoot>().path()) {
                Ok(catalog) => {
                    app.insert_resource(catalog);
                }
                Err(error) => {
                    app.init_resource::<SceneCatalog>()
                        .insert_resource(SceneContent::Failed(error));
                }
            }
        }
        app.init_resource::<SceneContent>()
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
