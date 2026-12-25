use super::VisualCatalog;
use crate::character::CharacterSkin;
use bevy::{
    asset::{LoadState, RecursiveDependencyLoadState},
    prelude::*,
    world_serialization::{WorldAssetRoot, WorldInstance, WorldInstanceSpawner},
};
use civic_game::VisualKey;

/// A placement may already have children from linked scenes before its visual is built.
#[derive(Component)]
pub(super) enum VisualBuild {
    Built,
    Failed(String),
}

/// Both the initial scene and later server placements must wait for their own models.
pub(crate) fn visuals_ready(world: &World, root: Entity) -> Result<bool, String> {
    let Some(catalog) = world.get_resource::<VisualCatalog>() else {
        return Ok(true);
    };
    if let Some(error) = catalog.error() {
        return Err(error.to_owned());
    }
    let mut ready = true;
    let mut pending = vec![root];
    while let Some(entity) = pending.pop() {
        if world.get::<VisualKey>(entity).is_some() {
            match world.get::<VisualBuild>(entity) {
                Some(VisualBuild::Failed(message)) => return Err(message.clone()),
                Some(VisualBuild::Built) => {}
                None => ready = false,
            }
        }
        if let Some(asset) = world.get::<WorldAssetRoot>(entity) {
            let server = world.resource::<AssetServer>();
            if let Some(CharacterSkin(Some(texture))) = world.get(entity) {
                if let LoadState::Failed(error) = server.load_state(texture.id()) {
                    return Err(error.to_string());
                }
                ready &= server.is_loaded_with_dependencies(texture.id());
            }
            if let LoadState::Failed(error) = server.load_state(asset.id()) {
                return Err(error.to_string());
            }
            if let RecursiveDependencyLoadState::Failed(error) =
                server.recursive_dependency_load_state(asset.id())
            {
                return Err(error.to_string());
            }
            ready &= server.is_loaded_with_dependencies(asset.id())
                && world.get::<WorldInstance>(entity).is_some_and(|instance| {
                    world
                        .resource::<WorldInstanceSpawner>()
                        .instance_is_ready(**instance)
                });
        }
        if let Some(children) = world.get::<Children>(entity) {
            pending.extend(children.iter());
        }
    }
    Ok(ready)
}
