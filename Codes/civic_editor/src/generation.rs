//! Transient generator preview; baking creates ordinary authored scene links.
use crate::document::{Codec, Library, Result};
use bevy::prelude::*;
use civic_game::{
    AreaObstacle, GeneratedScene, GeneratorCandidate, GeneratorPitch, LocalId, Placement,
    SceneCandidate, SceneGenerator, ScenePitch, SceneRecipe, SceneRef, SolidBox, generate_scenes,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Generator {
    pub owner: String,
    pub seed: u64,
    pub pitches: Vec<ScenePitch>,
    pub disabled: BTreeSet<String>,
    pub candidates: BTreeMap<String, u32>,
    pub preview: Vec<GeneratedScene>,
    pub diagnostics: Vec<String>,
}

pub fn restore(lib: &mut Library) {
    let Some(file) = lib.active() else { return };
    let Some(saved) = file.doc.world.get::<SceneGenerator>(file.doc.metadata) else {
        lib.generator = Generator::default();
        return;
    };
    let mut generator = Generator {
        owner: lib.active.clone(),
        seed: saved.seed,
        candidates: saved
            .candidates
            .iter()
            .map(|c| (c.key.clone(), c.weight))
            .collect(),
        ..default()
    };
    for pitch in &saved.pitches {
        if let Some(member) = lib.members.iter().find(|m| m.path == pitch.id)
            && let Some(placement) = lib.entity(member).get::<Placement>()
        {
            generator.pitches.push(ScenePitch {
                id: pitch.id.clone(),
                placement: *placement,
                required: false,
                pinned: pitch.pinned.clone(),
            });
            if !pitch.enabled {
                generator.disabled.insert(pitch.id.clone());
            }
        }
    }
    lib.generator = generator;
}

fn definition(generator: &Generator) -> SceneGenerator {
    SceneGenerator {
        seed: generator.seed,
        pitches: generator
            .pitches
            .iter()
            .map(|p| GeneratorPitch {
                id: p.id.clone(),
                pinned: p.pinned.clone(),
                enabled: !generator.disabled.contains(&p.id),
            })
            .collect(),
        candidates: generator
            .candidates
            .iter()
            .map(|(key, &weight)| GeneratorCandidate {
                key: key.clone(),
                weight,
            })
            .collect(),
    }
}

pub fn persist(lib: &mut Library, codec: &Codec) -> Result<()> {
    let recipe = definition(&lib.generator);
    let preview = lib.generator.preview.clone();
    let diagnostics = lib.generator.diagnostics.clone();
    lib.edit(codec, |doc, _| {
        if recipe.pitches.is_empty() {
            doc.world
                .entity_mut(doc.metadata)
                .remove::<SceneGenerator>();
        } else {
            doc.world.entity_mut(doc.metadata).insert(recipe);
        }
        Ok(())
    })?;
    lib.generator.preview = preview;
    lib.generator.diagnostics = diagnostics;
    Ok(())
}

pub fn capture(lib: &mut Library) -> Result<String> {
    let mut pitches = Vec::new();
    for member in &lib.members {
        if !lib.extraction_selection.contains(&member.path) || member.path.contains('/') {
            continue;
        }
        let entity = lib.entity(member);
        if entity.contains::<SceneRef>() || entity.contains::<SolidBox>() {
            return Err(
                "Use local marker entities without scene links or solids as pitches".into(),
            );
        }
        pitches.push(ScenePitch {
            id: member.path.clone(),
            placement: *entity.get::<Placement>().unwrap(),
            required: false,
            pinned: None,
        });
    }
    if pitches.is_empty() {
        return Err("Mark one or more local marker entities as pitches".into());
    }
    lib.generator = Generator {
        owner: lib.active.clone(),
        pitches,
        ..default()
    };
    lib.content_revision += 1;
    Ok("Pitches captured; add candidates from the scene library".into())
}

pub fn candidate(lib: &mut Library, key: &str) -> Result<String> {
    if lib.generator.owner != lib.active || lib.generator.pitches.is_empty() {
        return Err("Capture pitches first".into());
    }
    if key == lib.active || !lib.files.contains_key(key) {
        return Err("Choose another scene".into());
    }
    if lib.generator.candidates.contains_key(key)
        && lib
            .generator
            .pitches
            .iter()
            .any(|pitch| pitch.pinned.as_deref() == Some(key))
    {
        return Err("Unpin pitches using this candidate first".into());
    }
    if lib.generator.candidates.remove(key).is_none() {
        lib.generator.candidates.insert(key.to_string(), 1);
    }
    lib.generator.preview.clear();
    lib.content_revision += 1;
    Ok("Candidate selection updated".into())
}

pub fn preview(lib: &mut Library, reroll: bool) -> Result<String> {
    if lib.generator.owner != lib.active || lib.generator.pitches.is_empty() {
        return Err("Capture pitches first".into());
    }
    for pitch in &lib.generator.pitches {
        let current = lib
            .members
            .iter()
            .find(|m| m.path == pitch.id)
            .and_then(|m| lib.entity(m).get::<Placement>())
            .copied();
        if current != Some(pitch.placement) {
            return Err(format!(
                "Pitch {} changed; capture the pitches again",
                pitch.id
            ));
        }
    }
    let mut candidates = Vec::new();
    for (key, &weight) in &lib.generator.candidates {
        let file = lib
            .files
            .get(key)
            .ok_or_else(|| format!("Missing scene {key}"))?;
        let members = lib.check(&file.doc)?;
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for member in members {
            if let Some(shape) = lib.entity(&member).get::<SolidBox>() {
                let solid = shape.obstacle(member.pose);
                min = min.min(solid.center - solid.bounds());
                max = max.max(solid.center + solid.bounds());
            }
        }
        if !min.is_finite() {
            return Err(format!("{key} needs a solid footprint"));
        }
        candidates.push(SceneCandidate {
            key: key.clone(),
            weight,
            footprint: SolidBox {
                offset: (min + max) / 2.,
                half_size: (max - min) / 2.,
            },
        });
    }
    if candidates.is_empty() {
        return Err("Select at least one candidate".into());
    }
    let reserved: Vec<AreaObstacle> = lib
        .members
        .iter()
        .filter_map(|member| {
            lib.entity(member)
                .get::<SolidBox>()
                .map(|shape| shape.obstacle(member.pose))
        })
        .collect();
    let seed = if reroll {
        lib.generator.seed.wrapping_add(1)
    } else {
        lib.generator.seed
    };
    let result = generate_scenes(&SceneRecipe {
        id: lib.active.clone(),
        seed,
        pitches: lib
            .generator
            .pitches
            .iter()
            .filter(|p| !lib.generator.disabled.contains(&p.id))
            .cloned()
            .collect(),
        candidates,
        reserved,
    })
    .map_err(|e| e.to_string())?;
    lib.generator.seed = seed;
    lib.generator.preview = result.placements;
    lib.generator.diagnostics = result
        .diagnostics
        .into_iter()
        .map(|d| format!("{}: {}", d.pitch, d.reason))
        .collect();
    lib.content_revision += 1;
    Ok(format!(
        "Previewed {} placements; {} blocked",
        lib.generator.preview.len(),
        lib.generator.diagnostics.len()
    ))
}

pub fn pin(lib: &mut Library) -> Result<String> {
    let selected = lib.selected.clone();
    let pitch = lib
        .generator
        .pitches
        .iter_mut()
        .find(|p| p.id == selected)
        .ok_or("Select a captured pitch")?;
    if pitch.pinned.is_some() {
        pitch.pinned = None;
        return Ok("Pitch unpinned".into());
    }
    let choice = lib
        .generator
        .preview
        .iter()
        .find(|p| p.pitch == selected)
        .ok_or("Preview this pitch first")?;
    pitch.pinned = Some(choice.key.clone());
    Ok("Pitch pinned".into())
}

pub fn bake(lib: &mut Library, codec: &Codec) -> Result<String> {
    if lib.generator.owner != lib.active || lib.generator.preview.is_empty() {
        return Err("Preview placements first".into());
    }
    let displayed = lib.generator.preview.clone();
    preview(lib, false)?;
    if lib.generator.preview != displayed {
        return Err("Scene changed; review the updated preview before baking".into());
    }
    let generated = lib.generator.preview.clone();
    let count = generated.len();
    let mut recipe = definition(&lib.generator);
    for pitch in &mut recipe.pitches {
        if generated.iter().any(|item| item.pitch == pitch.id) {
            pitch.enabled = false;
        }
    }
    lib.edit(codec, |doc, _| {
        for item in generated {
            let id = format!("generated-{}", item.pitch);
            if doc
                .entities
                .iter()
                .any(|entity| doc.world.get::<LocalId>(*entity).is_some_and(|v| v.0 == id))
            {
                return Err(format!("Local ID {id} already exists"));
            }
            let entity = doc
                .world
                .spawn((LocalId(id), item.placement, SceneRef { key: item.key }))
                .id();
            doc.entities.push(entity);
        }
        doc.world.entity_mut(doc.metadata).insert(recipe);
        Ok(())
    })?;
    restore(lib);
    lib.content_revision += 1;
    Ok(format!("Baked {count} linked scenes"))
}
