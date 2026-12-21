use super::edits::{Edit, LiveScene, Pending, SceneEditStatus, SceneEdits};
use super::snapshot::generated_choices;
use crate::scene::{SessionSceneStatus, market::SessionRoot};
use bevy::prelude::*;
use civic_game::{SceneError, SceneInstance, SceneRequest};
use civic_protocol::{SceneFootprint, ScenePlacement};

fn valid_slot(slot: &str) -> bool {
    !slot.is_empty()
        && slot
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

pub(super) fn process(world: &mut World) {
    if !matches!(
        world.resource::<SessionSceneStatus>(),
        SessionSceneStatus::Ready
    ) {
        return;
    }
    let mut roots = world.query_filtered::<Entity, With<SessionRoot>>();
    let Ok(root) = roots.single(world) else {
        return;
    };
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    world.resource_scope(|world, mut edits: Mut<SceneEdits>| {
        let completed: Vec<_> = edits
            .pending
            .iter()
            .filter_map(|(slot, pending)| {
                if let Some(error) = world.get::<SceneError>(pending.entity) {
                    Some((slot.clone(), Err(error.to_string())))
                } else if world.get::<SceneInstance>(pending.entity).is_some() {
                    Some((slot.clone(), Ok(())))
                } else {
                    None
                }
            })
            .collect();
        for (slot, result) in completed {
            let mut pending = edits.pending.remove(&slot).unwrap();
            match result {
                Err(error) => {
                    if let Ok(entity) = world.get_entity_mut(pending.entity) {
                        entity.despawn();
                    }
                    edits
                        .statuses
                        .insert(pending.id, SceneEditStatus::Failed(error));
                }
                Ok(()) => {
                    pending.placement.generated = generated_choices(world, pending.entity);
                    let mut descendants = vec![pending.entity];
                    let mut i = 0;
                    while i < descendants.len() {
                        let entity = descendants[i];
                        if let Some(solid) = world.get::<civic_game::AreaObstacle>(entity) {
                            pending.placement.footprints.push(SceneFootprint {
                                center: solid.center.to_array(),
                                half_size: solid.bounds().to_array(),
                            });
                        }
                        if let Some(children) = world.get::<Children>(entity) {
                            descendants.extend(children.iter());
                        }
                        i += 1;
                    }
                    if let Some(old) = pending.previous
                        && let Ok(entity) = world.get_entity_mut(old)
                    {
                        entity.despawn();
                    }
                    edits.active.insert(
                        slot,
                        LiveScene {
                            entity: pending.entity,
                            placement: pending.placement,
                        },
                    );
                    edits.revision = edits
                        .revision
                        .checked_add(1)
                        .expect("scene revision overflow");
                    edits.statuses.insert(pending.id, SceneEditStatus::Applied);
                }
            }
        }
        while let Some(edit) = edits.queue.pop_front() {
            match edit {
                Edit::Place {
                    id,
                    slot,
                    key,
                    pose,
                    replace,
                    seed,
                } => {
                    let previous = edits.active.get(&slot).map(|live| live.entity);
                    let failure = if !valid_slot(&slot) {
                        Some("invalid slot")
                    } else if edits.pending.contains_key(&slot) {
                        Some("slot has a pending edit")
                    } else if replace && previous.is_none() {
                        Some("slot is empty")
                    } else if !replace && previous.is_some() {
                        Some("slot is occupied")
                    } else {
                        None
                    };
                    if let Some(error) = failure {
                        edits
                            .statuses
                            .insert(id, SceneEditStatus::Failed(error.into()));
                        continue;
                    }
                    let placement = ScenePlacement {
                        slot: slot.clone(),
                        key: key.clone(),
                        translation: pose.translation.to_array(),
                        rotation_degrees: pose.rotation_degrees.to_array(),
                        scale: pose.scale.to_array(),
                        seed,
                        footprints: vec![],
                        generated: vec![],
                    };
                    let mut request = SceneRequest::new(key, pose).with_clearance(previous);
                    if let Some(seed) = seed {
                        request = request.with_seed(seed);
                    }
                    let entity = world.spawn((request, ChildOf(root))).id();
                    edits.pending.insert(
                        slot,
                        Pending {
                            id,
                            entity,
                            placement,
                            previous,
                        },
                    );
                }
                Edit::Remove { id, slot } => {
                    if edits.pending.contains_key(&slot) {
                        edits.statuses.insert(
                            id,
                            SceneEditStatus::Failed("slot has a pending edit".into()),
                        );
                    } else if let Some(old) = edits.active.remove(&slot) {
                        if let Ok(entity) = world.get_entity_mut(old.entity) {
                            entity.despawn();
                        }
                        edits.revision = edits
                            .revision
                            .checked_add(1)
                            .expect("scene revision overflow");
                        edits.statuses.insert(id, SceneEditStatus::Applied);
                    } else {
                        edits
                            .statuses
                            .insert(id, SceneEditStatus::Failed("slot is empty".into()));
                    }
                }
                Edit::Cancel { id, target } => {
                    let slot = edits
                        .pending
                        .iter()
                        .find_map(|(slot, p)| (p.id == target).then(|| slot.clone()));
                    if let Some(slot) = slot {
                        let pending = edits.pending.remove(&slot).unwrap();
                        if let Ok(entity) = world.get_entity_mut(pending.entity) {
                            entity.despawn();
                        }
                        edits.statuses.insert(target, SceneEditStatus::Cancelled);
                        edits.statuses.insert(id, SceneEditStatus::Applied);
                    } else {
                        edits
                            .statuses
                            .insert(id, SceneEditStatus::Failed("request is not pending".into()));
                    }
                }
            }
        }
    });
}
