//! Canonical shared scene catalog fingerprint for session content agreement.
use super::{
    GenerationResult, SceneCandidate, SceneCatalog, SceneGenerator, ScenePitch, SceneRecipe,
    SceneRef, SceneSchema, SolidBox, VisualKey, generate_scenes, serialization::FileEntity,
};
use bevy::{asset::LoadState, prelude::*, world_serialization::DynamicWorld};
use std::collections::{BTreeMap, HashMap, HashSet};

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
    let mut handles = std::mem::take(&mut world.resource_mut::<CatalogHandles>().handles);
    let result = (|| -> Result<Option<CompiledContent>, String> {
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
        let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (key, doc) in &docs {
            let mut refs: Vec<String> = doc
                .entities
                .iter()
                .filter_map(|id| doc.world.get::<SceneRef>(*id).map(|r| r.key.clone()))
                .collect();
            if let Some(generator) = doc.world.get::<SceneGenerator>(doc.metadata) {
                refs.extend(
                    generator
                        .candidates
                        .iter()
                        .map(|candidate| candidate.key.clone()),
                );
            }
            for reference in &refs {
                if !docs.contains_key(reference) {
                    return Err(format!("{key}: unknown referenced scene {reference}"));
                }
            }
            graph.insert(key.clone(), refs);
        }
        fn visit(
            key: &str,
            graph: &BTreeMap<String, Vec<String>>,
            path: &mut HashSet<String>,
            done: &mut HashSet<String>,
            order: &mut Vec<String>,
        ) -> Result<(), String> {
            if done.contains(key) {
                return Ok(());
            }
            if path.len() >= super::loading::MAX_DEPTH {
                return Err(format!("{key}: scene reference nesting limit exceeded"));
            }
            if !path.insert(key.to_string()) {
                return Err(format!("scene reference cycle through {key}"));
            }
            for child in &graph[key] {
                visit(child, graph, path, done, order)?;
            }
            path.remove(key);
            done.insert(key.to_string());
            order.push(key.to_string());
            Ok(())
        }
        let mut done = HashSet::new();
        let mut order = Vec::new();
        for key in graph.keys() {
            visit(key, &graph, &mut HashSet::new(), &mut done, &mut order)?;
        }
        fn solids(
            key: &str,
            docs: &BTreeMap<String, super::super::SceneDocument>,
            generated: &BTreeMap<String, GenerationResult>,
            parent: GlobalTransform,
            depth: usize,
            remaining: &mut usize,
            output: &mut Vec<crate::AreaObstacle>,
        ) -> Result<(), String> {
            if depth >= super::loading::MAX_DEPTH {
                return Err(format!("{key}: nesting limit exceeded"));
            }
            let doc = &docs[key];
            for &entity in &doc.entities {
                *remaining = remaining
                    .checked_sub(1)
                    .ok_or("expanded entity limit exceeded")?;
                let local = doc.world.get::<super::super::Placement>(entity).unwrap();
                let pose = parent.mul_transform(local.transform());
                if !super::definition::valid_pose(pose) {
                    return Err(format!("{key}: invalid composed generator transform"));
                }
                if let Some(shape) = doc.world.get::<SolidBox>(entity) {
                    let obstacle = shape.obstacle(pose);
                    if !(obstacle.center.abs() + obstacle.bounds()).is_finite() {
                        return Err(format!("{key}: invalid generated footprint"));
                    }
                    output.push(obstacle);
                }
                if let Some(reference) = doc.world.get::<SceneRef>(entity) {
                    solids(
                        &reference.key,
                        docs,
                        generated,
                        pose,
                        depth + 1,
                        remaining,
                        output,
                    )?;
                }
            }
            if let Some(result) = generated.get(key) {
                for item in &result.placements {
                    solids(
                        &item.key,
                        docs,
                        generated,
                        parent.mul_transform(item.placement.transform()),
                        depth + 1,
                        remaining,
                        output,
                    )?;
                }
            }
            Ok(())
        }
        let mut generated: BTreeMap<String, GenerationResult> = BTreeMap::new();
        let mut recipes = BTreeMap::new();
        for key in &order {
            let doc = &docs[key];
            let Some(generator) = doc.world.get::<SceneGenerator>(doc.metadata) else {
                continue;
            };
            let members = doc
                .compose(|key| docs.get(key))
                .map_err(|e| e.to_string())?;
            let mut candidates = Vec::new();
            for candidate in &generator.candidates {
                let mut shapes = Vec::new();
                let mut remaining = super::loading::MAX_ENTITIES;
                solids(
                    &candidate.key,
                    &docs,
                    &generated,
                    GlobalTransform::IDENTITY,
                    0,
                    &mut remaining,
                    &mut shapes,
                )?;
                let mut min = Vec3::splat(f32::INFINITY);
                let mut max = Vec3::splat(f32::NEG_INFINITY);
                for solid in shapes {
                    min = min.min(solid.center - solid.bounds());
                    max = max.max(solid.center + solid.bounds());
                }
                if !min.is_finite() {
                    return Err(format!(
                        "{}: candidate {} has no solid footprint",
                        key, candidate.key
                    ));
                }
                candidates.push(SceneCandidate {
                    key: candidate.key.clone(),
                    weight: candidate.weight,
                    footprint: SolidBox {
                        offset: (min + max) / 2.,
                        half_size: (max - min) / 2.,
                    },
                });
            }
            let pitches = generator
                .pitches
                .iter()
                .filter(|pitch| pitch.enabled)
                .map(|pitch| {
                    let member = members
                        .iter()
                        .find(|member| member.path == pitch.id)
                        .expect("validated pitch");
                    ScenePitch {
                        id: pitch.id.clone(),
                        placement: *docs[&member.source]
                            .world
                            .get::<super::Placement>(member.entity)
                            .unwrap(),
                        required: false,
                        pinned: pitch.pinned.clone(),
                    }
                })
                .collect();
            let mut reserved = Vec::new();
            let mut remaining = super::loading::MAX_ENTITIES;
            solids(
                key,
                &docs,
                &generated,
                GlobalTransform::IDENTITY,
                0,
                &mut remaining,
                &mut reserved,
            )?;
            let recipe = SceneRecipe {
                id: key.clone(),
                seed: generator.seed,
                pitches,
                candidates,
                reserved,
            };
            let result = generate_scenes(&recipe).map_err(|e| e.to_string())?;
            recipes.insert(key.clone(), recipe);
            generated.insert(key.clone(), result);
        }
        let mut hasher = blake3::Hasher::new();
        hasher.update(b"civic-shared-scene-catalog-v1\0");
        for (key, mut doc) in docs {
            if let Some(mut generator) = doc.world.get_mut::<SceneGenerator>(doc.metadata) {
                generator.candidates.sort_by(|a, b| a.key.cmp(&b.key));
                generator.pitches.sort_by(|a, b| a.id.cmp(&b.id));
            }
            for entity in std::iter::once(doc.metadata).chain(doc.entities.iter().copied()) {
                doc.world
                    .entity_mut(entity)
                    .remove::<(VisualKey, FileEntity)>();
            }
            let text = doc.serialize(schema).map_err(|e| e.to_string())?;
            for bytes in [key.as_bytes(), text.as_bytes()] {
                hasher.update(&(bytes.len() as u64).to_le_bytes());
                hasher.update(bytes);
            }
        }
        Ok(Some((*hasher.finalize().as_bytes(), generated, recipes)))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CivicScenePlugin;
    use bevy::asset::{
        AssetPlugin,
        io::{
            AssetSourceBuilder, AssetSourceId,
            memory::{Dir, MemoryAssetReader},
        },
    };
    use std::time::{Duration, Instant};

    fn digest(source: &str) -> [u8; 32] {
        let files = Dir::default();
        files.insert_asset_text("stall.scn.ron".as_ref(), source);
        let root = files.clone();
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: root.clone() })),
        )
        .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin))
        .insert_resource(SceneCatalog {
            paths: HashMap::from([("market.stall".into(), "stall.scn.ron".into())]),
        });
        app.finish();
        app.cleanup();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            match app.world().resource::<SceneContent>() {
                SceneContent::Ready(digest) => return *digest,
                SceneContent::Failed(error) => panic!("{error}"),
                SceneContent::Loading => {}
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn digest_ignores_file_keys_and_visual_paths_but_tracks_gameplay() {
        let scene = include_str!("../../../../Assets/Scenes/Market/stall.scn.ron");
        let baseline = digest(scene);
        let visual = scene
            .replace("4294967293", "4294967100")
            .replace("market.counter", "other.counter");
        assert_eq!(digest(&visual), baseline);
        let first = scene.find("\"civic::scene::LocalId\"").unwrap();
        let second = scene[first..].find("\"civic::scene::Placement\"").unwrap() + first;
        let third = scene[second..].find("\"civic::scene::Socket\"").unwrap() + second;
        let reordered = format!(
            "{}{}{}{}",
            &scene[..first],
            &scene[second..third],
            &scene[first..second],
            &scene[third..]
        );
        assert_eq!(digest(&reordered), baseline);
        let gameplay = scene.replace("half_size: (1.1, 0.5, 0.62)", "half_size: (2.1, 0.5, 0.62)");
        assert_ne!(digest(&gameplay), baseline);
    }

    #[test]
    fn generated_scene_can_itself_generate_another_scene() {
        let files = Dir::default();
        let scene = |key: &str, candidate: &str, pitch: &str| {
            format!(
                r#"(
            resources: {{}},
            entities: {{
                4294967293: (components: {{
                    "civic::scene::LocalId": ("{pitch}"),
                    "civic::scene::Placement": (
                        translation: (0.0, 0.0, 0.0),
                        rotation_degrees: (0.0, 0.0, 0.0),
                        scale: (1.0, 1.0, 1.0),
                    ),
                }}),
                4294967294: (components: {{
                    "civic::scene::SceneInfo": (key: "{key}", version: 1, bounds: None),
                    "civic::scene::SceneGenerator": (
                        seed: 1,
                        pitches: [(id: "{pitch}", pinned: Some("{candidate}"), enabled: true)],
                        candidates: [(key: "{candidate}", weight: 1)],
                    ),
                }}),
            }},
        )"#
            )
        };
        files.insert_asset_text("a.scn.ron".as_ref(), &scene("gen.a", "gen.b", "a"));
        files.insert_asset_text("b.scn.ron".as_ref(), &scene("gen.b", "market.stall", "b"));
        let varied = scene("gen.c", "gen.b", "c")
            .replace("pinned: Some(\"gen.b\")", "pinned: None")
            .replace(
                "candidates: [(key: \"gen.b\", weight: 1)]",
                "candidates: [(key: \"gen.b\", weight: 1), (key: \"market.stall\", weight: 1)]",
            );
        files.insert_asset_text("c.scn.ron".as_ref(), &varied);
        files.insert_asset_text(
            "stall.scn.ron".as_ref(),
            include_str!("../../../../Assets/Scenes/Market/stall.scn.ron"),
        );
        let root = files.clone();
        let mut app = App::new();
        app.register_asset_source(
            AssetSourceId::Default,
            AssetSourceBuilder::new(move || Box::new(MemoryAssetReader { root: root.clone() })),
        )
        .add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin))
        .insert_resource(SceneCatalog {
            paths: HashMap::from([
                ("gen.a".into(), "a.scn.ron".into()),
                ("gen.b".into(), "b.scn.ron".into()),
                ("gen.c".into(), "c.scn.ron".into()),
                ("market.stall".into(), "stall.scn.ron".into()),
            ]),
        });
        app.finish();
        app.cleanup();
        let ticket = app
            .world_mut()
            .spawn(crate::SceneRequest::new("gen.a", Default::default()))
            .id();
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            app.update();
            if let Some(error) = app.world().get::<crate::SceneError>(ticket) {
                panic!("{error}");
            }
            if app.world().get::<crate::SceneInstance>(ticket).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        let counter =
            crate::SceneInstance::find(app.world(), ticket, "generated-a/generated-b/counter")
                .unwrap();
        assert!(app.world().get::<crate::AreaObstacle>(counter).is_some());
        assert_eq!(
            crate::SceneInstance::generated(app.world(), ticket).len(),
            2
        );
        let client = app
            .world_mut()
            .spawn(crate::SceneRequest::for_client("gen.a", Default::default()))
            .id();
        loop {
            app.update();
            if let Some(error) = app.world().get::<crate::SceneError>(client) {
                panic!("{error}");
            }
            if app.world().get::<crate::SceneInstance>(client).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(
            crate::SceneInstance::generated(app.world(), ticket),
            crate::SceneInstance::generated(app.world(), client)
        );
        let client_counter =
            crate::SceneInstance::find(app.world(), client, "generated-a/generated-b/counter")
                .unwrap();
        assert!(
            app.world()
                .get::<crate::AreaObstacle>(client_counter)
                .is_none()
        );
        let saved = app
            .world()
            .resource::<SceneSchema>()
            .serialize(
                app.world(),
                app.world().get::<Children>(ticket).unwrap().iter(),
            )
            .unwrap();
        assert!(saved.contains("civic::scene::SceneGenerator"));
        assert!(!saved.contains("generated-a"));
        let mut recipe = app.world().resource::<SceneGenerated>().1["gen.a"].clone();
        recipe.seed = 123;
        let expected = generate_scenes(&recipe).unwrap().placements[0].key.clone();
        let seeded = app
            .world_mut()
            .spawn(crate::SceneRequest::new("gen.a", Default::default()).with_seed(123))
            .id();
        loop {
            app.update();
            if let Some(error) = app.world().get::<crate::SceneError>(seeded) {
                panic!("{error}");
            }
            if app.world().get::<crate::SceneInstance>(seeded).is_some() {
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(
            crate::SceneInstance::generated(app.world(), seeded)[0].1,
            expected
        );
        let mut recipe = app.world().resource::<SceneGenerated>().1["gen.c"].clone();
        let outcomes: Vec<_> = (0..32)
            .map(|seed| {
                recipe.seed = seed;
                (
                    seed,
                    generate_scenes(&recipe).unwrap().placements[0].key.clone(),
                )
            })
            .collect();
        let other = outcomes
            .iter()
            .find(|(_, choice)| choice != &outcomes[0].1)
            .unwrap();
        for (seed, choice) in [&outcomes[0], other] {
            let instance = app
                .world_mut()
                .spawn(crate::SceneRequest::new("gen.c", Default::default()).with_seed(*seed))
                .id();
            loop {
                app.update();
                if let Some(error) = app.world().get::<crate::SceneError>(instance) {
                    panic!("{error}");
                }
                if app.world().get::<crate::SceneInstance>(instance).is_some() {
                    break;
                }
                assert!(Instant::now() < deadline);
                std::thread::sleep(Duration::from_millis(1));
            }
            assert_eq!(
                &crate::SceneInstance::generated(app.world(), instance)[0].1,
                choice
            );
        }
        app.world_mut().entity_mut(ticket).despawn();
        assert!(app.world().get_entity(counter).is_err());
        assert!(app.world().get_entity(client_counter).is_ok());
    }
}
