//! Deterministic, graphics-independent scene placement.
use super::definition::{Placement, SceneError, SolidBox, valid_key};
use crate::AreaObstacle;
use bevy::prelude::*;
use std::collections::HashSet;

/// Persisted generator settings on the scene metadata entity.
#[derive(Component, Reflect, Debug, Clone, Default)]
#[reflect(Component)]
#[type_path = "civic::scene"]
pub struct SceneGenerator {
    pub seed: u64,
    pub pitches: Vec<GeneratorPitch>,
    pub candidates: Vec<GeneratorCandidate>,
}

#[derive(Reflect, Debug, Clone)]
pub struct GeneratorPitch {
    pub id: String,
    pub pinned: Option<String>,
    pub enabled: bool,
}

#[derive(Reflect, Debug, Clone)]
pub struct GeneratorCandidate {
    pub key: String,
    pub weight: u32,
}

/// A candidate's local solid is a conservative footprint for placement checks.
#[derive(Clone, Debug)]
pub struct SceneCandidate {
    pub key: String,
    pub weight: u32,
    pub footprint: SolidBox,
}

/// An authored placement site. A pin fixes the chosen candidate across rerolls.
#[derive(Clone, Debug)]
pub struct ScenePitch {
    pub id: String,
    pub placement: Placement,
    pub required: bool,
    pub pinned: Option<String>,
}

#[derive(Clone, Debug)]
pub struct SceneRecipe {
    pub id: String,
    pub seed: u64,
    pub pitches: Vec<ScenePitch>,
    pub candidates: Vec<SceneCandidate>,
    pub reserved: Vec<AreaObstacle>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedScene {
    pub pitch: String,
    pub key: String,
    pub placement: Placement,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GenerationDiagnostic {
    pub pitch: String,
    pub reason: String,
}

#[derive(Clone, Debug, Default)]
pub struct GenerationResult {
    pub placements: Vec<GeneratedScene>,
    pub diagnostics: Vec<GenerationDiagnostic>,
}

// FNV-1a and SplitMix64 are specified here so compiler/library upgrades do not
// change authored seeds. The generator version is part of the seed domain.
fn pitch_seed(recipe: &SceneRecipe, pitch: &str) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in b"civic-scene-generator-v1\0"
        .iter()
        .chain(recipe.id.as_bytes())
        .chain([0].iter())
        .chain(pitch.as_bytes())
    {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3);
    }
    hash ^ recipe.seed
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut value = *state;
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

fn overlaps(a: &AreaObstacle, b: &AreaObstacle) -> bool {
    (a.center - b.center)
        .abs()
        .cmplt(a.bounds() + b.bounds())
        .all()
}

/// Resolve choices in stable pitch/key order. Reserved volumes include authored
/// geometry, paths, and clearances. Bounds are conservative world-space AABBs.
pub fn generate_scenes(recipe: &SceneRecipe) -> Result<GenerationResult, SceneError> {
    if !valid_key(&recipe.id) {
        return Err(SceneError::new(&recipe.id, "invalid generator id"));
    }
    let mut keys = HashSet::new();
    for candidate in &recipe.candidates {
        if !valid_key(&candidate.key)
            || !keys.insert(candidate.key.as_str())
            || candidate.weight == 0
            || !candidate.footprint.offset.is_finite()
            || !candidate.footprint.half_size.is_finite()
            || candidate.footprint.half_size.min_element() <= 0.
        {
            return Err(SceneError::new(
                &recipe.id,
                format!("invalid or duplicate candidate {}", candidate.key),
            ));
        }
    }
    let mut ids = HashSet::new();
    for pitch in &recipe.pitches {
        if !valid_key(&pitch.id) || !ids.insert(pitch.id.as_str()) || !pitch.placement.valid() {
            return Err(SceneError::new(
                &recipe.id,
                format!("invalid or duplicate pitch {}", pitch.id),
            ));
        }
        if pitch
            .pinned
            .as_ref()
            .is_some_and(|key| !keys.contains(key.as_str()))
        {
            return Err(SceneError::new(&pitch.id, "unknown pinned candidate"));
        }
    }
    if recipe
        .reserved
        .iter()
        .any(|v| !v.center.is_finite() || !v.half_axes.is_finite())
    {
        return Err(SceneError::new(&recipe.id, "invalid reserved volume"));
    }
    let mut pitches: Vec<_> = recipe.pitches.iter().collect();
    pitches.sort_by_key(|p| (p.pinned.is_none(), &p.id));
    let mut candidates: Vec<_> = recipe.candidates.iter().collect();
    candidates.sort_by_key(|c| &c.key);
    let mut occupied = recipe.reserved.clone();
    let mut result = GenerationResult::default();
    for pitch in pitches {
        let mut choices: Vec<_> = candidates
            .iter()
            .copied()
            .filter(|candidate| {
                pitch
                    .pinned
                    .as_ref()
                    .is_none_or(|key| key == &candidate.key)
            })
            .collect();
        let mut random = pitch_seed(recipe, &pitch.id);
        let mut chosen = None;
        while !choices.is_empty() {
            let total: u64 = choices.iter().map(|c| u64::from(c.weight)).sum();
            let mut draw = next_random(&mut random) % total;
            let index = choices
                .iter()
                .position(|c| {
                    if draw < u64::from(c.weight) {
                        true
                    } else {
                        draw -= u64::from(c.weight);
                        false
                    }
                })
                .unwrap();
            let candidate = choices.remove(index);
            let solid = candidate
                .footprint
                .obstacle(GlobalTransform::from(pitch.placement.transform()));
            if (solid.center.abs() + solid.bounds()).is_finite()
                && occupied.iter().all(|other| !overlaps(&solid, other))
            {
                occupied.push(solid);
                chosen = Some(candidate);
                break;
            }
        }
        if let Some(candidate) = chosen {
            result.placements.push(GeneratedScene {
                pitch: pitch.id.clone(),
                key: candidate.key.clone(),
                placement: pitch.placement,
            });
        } else if pitch.required || pitch.pinned.is_some() {
            return Err(SceneError::new(
                &pitch.id,
                "required pitch has no clear candidate",
            ));
        } else {
            result.diagnostics.push(GenerationDiagnostic {
                pitch: pitch.id.clone(),
                reason: "no clear candidate".into(),
            });
        }
    }
    result.placements.sort_by(|a, b| a.pitch.cmp(&b.pitch));
    result.diagnostics.sort_by(|a, b| a.pitch.cmp(&b.pitch));
    Ok(result)
}
