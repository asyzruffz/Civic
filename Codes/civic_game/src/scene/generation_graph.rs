//! Compile authored generator graphs for runtime and editor previews.
use super::{
    GenerationResult, Placement, SceneCandidate, SceneDocument, SceneGenerator, ScenePitch,
    SceneRecipe, SceneRef, SolidBox, SolidCapsule, SolidSphere, definition::valid_pose,
    generate_scenes, loading::MAX_DEPTH, loading::MAX_ENTITIES,
};
use crate::AreaBox;
use bevy::prelude::*;
use std::collections::{BTreeMap, HashSet};

/// Resolved results and their input recipes, keyed by the owning scene.
#[derive(Default)]
pub struct CompiledGenerators {
    pub results: BTreeMap<String, GenerationResult>,
    pub recipes: BTreeMap<String, SceneRecipe>,
}

/// Compile every supplied scene, validating linked and generator references.
pub fn compile_scene_generators(
    docs: &BTreeMap<String, &SceneDocument>,
) -> Result<CompiledGenerators, String> {
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, doc) in docs {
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
        if path.len() >= MAX_DEPTH {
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
        docs: &BTreeMap<String, &SceneDocument>,
        generated: &BTreeMap<String, GenerationResult>,
        parent: GlobalTransform,
        depth: usize,
        remaining: &mut usize,
        output: &mut Vec<AreaBox>,
    ) -> Result<(), String> {
        if depth >= MAX_DEPTH {
            return Err(format!("{key}: nesting limit exceeded"));
        }
        let doc = &docs[key];
        for &entity in &doc.entities {
            *remaining = remaining
                .checked_sub(1)
                .ok_or("expanded entity limit exceeded")?;
            let local = doc
                .world
                .get::<Placement>(entity)
                .ok_or_else(|| format!("{key}: missing placement"))?;
            let pose = parent.mul_transform(local.transform());
            if !valid_pose(pose) {
                return Err(format!("{key}: invalid composed generator transform"));
            }
            if let Some(shape) = doc.world.get::<SolidBox>(entity) {
                let obstacle = shape.obstacle(pose);
                if !(obstacle.center.abs() + obstacle.bounds()).is_finite() {
                    return Err(format!("{key}: invalid generated footprint"));
                }
                output.push(obstacle);
            }
            if let Some(shape) = doc.world.get::<SolidCapsule>(entity) {
                let capsule = shape
                    .obstacle(pose)
                    .ok_or_else(|| format!("{key}: invalid capsule transform"))?;
                output.push(capsule.bounds_box());
            }
            if let Some(shape) = doc.world.get::<SolidSphere>(entity) {
                let sphere = shape
                    .obstacle(pose)
                    .ok_or_else(|| format!("{key}: invalid sphere transform"))?;
                output.push(sphere.bounds_box());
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
            .compose(|key| docs.get(key).copied())
            .map_err(|e| e.to_string())?;
        let mut candidates = Vec::new();
        for candidate in &generator.candidates {
            let mut shapes = Vec::new();
            let mut remaining = MAX_ENTITIES;
            solids(
                &candidate.key,
                docs,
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
            .map(|pitch| -> Result<ScenePitch, String> {
                let member = members
                    .iter()
                    .find(|member| member.path == pitch.id)
                    .ok_or_else(|| format!("{key}: missing generator pitch {}", pitch.id))?;
                let placement = *docs[&member.source]
                    .world
                    .get::<Placement>(member.entity)
                    .ok_or_else(|| format!("{key}: missing placement for {}", pitch.id))?;
                Ok(ScenePitch {
                    id: pitch.id.clone(),
                    placement,
                    required: false,
                    pinned: pitch.pinned.clone(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut reserved = Vec::new();
        let mut remaining = MAX_ENTITIES;
        solids(
            key,
            docs,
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
    Ok(CompiledGenerators {
        results: generated,
        recipes,
    })
}

/// Compile the graph reachable from one scene, including generator candidates.
pub fn compile_scene_graph<'a>(
    root: &'a SceneDocument,
    lookup: impl Fn(&str) -> Option<&'a SceneDocument>,
) -> Result<CompiledGenerators, String> {
    let mut docs = BTreeMap::new();
    let mut queue = vec![root];
    while let Some(doc) = queue.pop() {
        let key = doc.info().key.clone();
        if docs.contains_key(&key) {
            continue;
        }
        docs.insert(key.clone(), doc);
        let mut refs: Vec<&str> = doc
            .entities
            .iter()
            .filter_map(|id| doc.world.get::<SceneRef>(*id).map(|r| r.key.as_str()))
            .collect();
        if let Some(generator) = doc.world.get::<SceneGenerator>(doc.metadata) {
            refs.extend(
                generator
                    .candidates
                    .iter()
                    .map(|candidate| candidate.key.as_str()),
            );
        }
        for child in refs {
            let next = lookup(child)
                .filter(|v| v.info().key == child)
                .ok_or_else(|| format!("{key}: unknown referenced scene {child}"))?;
            queue.push(next);
        }
    }
    compile_scene_generators(&docs)
}
