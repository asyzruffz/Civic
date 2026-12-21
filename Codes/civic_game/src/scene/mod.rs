//! Shared scene definitions used by simulation and presentation.

mod composition;
mod definition;
mod instance;
mod loading;
pub mod market;
mod serialization;

pub use composition::SceneMember;
pub use definition::*;
pub use instance::{ClientSceneEntity, SceneInstance, ScenePose, select_scene_spawn};
pub use loading::{SceneCatalog, SceneInstanceMode, SceneRequest};
pub use serialization::{SceneDocument, SceneSchema};

use bevy::{prelude::*, world_serialization::WorldSerializationPlugin};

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
            .add_systems(
                PreUpdate,
                loading::advance.run_if(any_with_component::<SceneRequest>),
            );
    }
}
