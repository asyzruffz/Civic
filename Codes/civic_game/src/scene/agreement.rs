//! Canonical shared scene catalog fingerprint for session content agreement.
use super::{
    GenerationResult, SceneCatalog, SceneGenerator, SceneRecipe, SceneSchema, VisualKey,
    compile_scene_generators, serialization::FileEntity,
};
use crate::{GameData, OcclusionBounds, data::DataError};
use bevy::{asset::LoadState, prelude::*, world_serialization::DynamicWorld};
use blake3::Hasher;
use ron::to_string as serialize_ron;
use std::{
    collections::{BTreeMap, HashMap},
    iter, mem,
};

#[derive(Resource, Default, Debug)]
pub enum SceneContent {
    #[default]
    Loading,
    Ready([u8; 32]),
    Failed(String),
}

/// Resolved generator output for the validated catalog.
#[derive(Resource, Default)]
pub struct SceneGenerated(
    pub BTreeMap<String, GenerationResult>,
    pub BTreeMap<String, SceneRecipe>,
);

type CompiledContent = (
    [u8; 32],
    BTreeMap<String, GenerationResult>,
    BTreeMap<String, SceneRecipe>,
);

#[derive(Resource, Default)]
pub(super) struct CatalogHandles {
    paths: BTreeMap<String, String>,
    handles: HashMap<String, Handle<DynamicWorld>>,
}

pub(super) fn fingerprint(world: &mut World) {
    if !world.is_resource_changed::<SceneCatalog>()
        && !matches!(world.resource::<SceneContent>(), SceneContent::Loading)
    {
        return;
    }
    let paths: BTreeMap<_, _> = world
        .resource::<SceneCatalog>()
        .paths
        .iter()
        .map(|(key, path)| (key.clone(), path.clone()))
        .collect();
    if world.resource::<CatalogHandles>().paths != paths {
        let mut state = world.resource_mut::<CatalogHandles>();
        state.paths = paths.clone();
        state.handles.clear();
        *world.resource_mut::<SceneContent>() = SceneContent::Loading;
    }
    if !matches!(world.resource::<SceneContent>(), SceneContent::Loading) {
        return;
    }
    let mut handles = mem::take(&mut world.resource_mut::<CatalogHandles>().handles);
    let result = (|| -> Result<Option<CompiledContent>, String> {
        if let Some(error) = world.get_resource::<DataError>() {
            return Err(error.0.clone());
        }
        let server = world.resource::<AssetServer>();
        let assets = world.resource::<Assets<DynamicWorld>>();
        let schema = world.resource::<SceneSchema>();
        let mut docs = BTreeMap::new();
        for (key, path) in &paths {
            handles
                .entry(key.clone())
                .or_insert_with(|| server.load(path.clone()));
        }
        for (key, path) in &paths {
            let handle = &handles[key];
            let Some(scene) = assets.get(handle) else {
                if let LoadState::Failed(error) = server.load_state(handle.id()) {
                    return Err(format!("{path}: {error}"));
                }
                return Ok(None);
            };
            let (_, doc) = schema.read(scene, path).map_err(|e| e.to_string())?;
            if doc.info().key != *key {
                return Err(format!("{path}: unexpected scene key"));
            }
            docs.insert(key.clone(), doc);
        }
        let documents = docs.iter().map(|(key, doc)| (key.clone(), doc)).collect();
        let compiled = compile_scene_generators(&documents)?;
        let mut hasher = Hasher::new();
        hasher.update(b"civic-shared-scene-catalog-v1\0");
        if let Some(data) = world.get_resource::<GameData>() {
            hasher.update(serialize_ron(data).map_err(|e| e.to_string())?.as_bytes());
        }
        for (key, mut doc) in docs {
            if let Some(mut generator) = doc.world.get_mut::<SceneGenerator>(doc.metadata) {
                generator.candidates.sort_by(|a, b| a.key.cmp(&b.key));
                generator.pitches.sort_by(|a, b| a.id.cmp(&b.id));
            }
            for entity in iter::once(doc.metadata).chain(doc.entities.iter().copied()) {
                doc.world
                    .entity_mut(entity)
                    .remove::<(VisualKey, OcclusionBounds, FileEntity)>();
            }
            let text = doc.serialize(schema).map_err(|e| e.to_string())?;
            for bytes in [key.as_bytes(), text.as_bytes()] {
                hasher.update(&(bytes.len() as u64).to_le_bytes());
                hasher.update(bytes);
            }
        }
        Ok(Some((
            *hasher.finalize().as_bytes(),
            compiled.results,
            compiled.recipes,
        )))
    })();
    match result {
        Ok(None) => world.resource_mut::<CatalogHandles>().handles = handles,
        Ok(Some((digest, generated, recipes))) => {
            *world.resource_mut::<SceneGenerated>() = SceneGenerated(generated, recipes);
            *world.resource_mut::<SceneContent>() = SceneContent::Ready(digest);
        }
        Err(error) => *world.resource_mut::<SceneContent>() = SceneContent::Failed(error),
    }
}
