use bevy::prelude::*;
use civic_game::{GenerationResult, Placement};
use civic_protocol::{GeneratedChoice, ScenePlacement, SceneSnapshot};
use std::collections::{BTreeMap, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SceneEditStatus {
    Pending,
    Applied,
    Cancelled,
    Failed(String),
}

#[derive(Clone)]
pub(super) struct LiveScene {
    pub(super) entity: Entity,
    pub(super) placement: ScenePlacement,
}

pub(super) struct Pending {
    pub(super) id: u64,
    pub(super) entity: Entity,
    pub(super) placement: ScenePlacement,
    pub(super) previous: Option<Entity>,
}

pub(super) enum Edit {
    Place {
        id: u64,
        slot: String,
        key: String,
        pose: Placement,
        replace: bool,
        seed: Option<u64>,
    },
    Remove {
        id: u64,
        slot: String,
    },
    Cancel {
        id: u64,
        target: u64,
    },
}

/// Authoritative server API. Statuses remain available until explicitly forgotten.
#[derive(Resource, Default)]
pub struct SceneEdits {
    pub(super) next: u64,
    pub(super) queue: VecDeque<Edit>,
    pub(super) statuses: BTreeMap<u64, SceneEditStatus>,
    pub(super) active: BTreeMap<String, LiveScene>,
    pub(super) pending: BTreeMap<String, Pending>,
    pub(super) revision: u64,
    pub(super) sent: Option<(Entity, u64, [u8; 32])>,
    pub(super) root_generated: Option<Vec<GeneratedChoice>>,
}

impl SceneEdits {
    /// Queue resolved generator output through the same checked placement path.
    pub fn place_generated(&mut self, result: &GenerationResult) -> Vec<u64> {
        result
            .placements
            .iter()
            .map(|item| self.place(item.pitch.clone(), item.key.clone(), item.placement))
            .collect()
    }

    fn ticket(&mut self) -> u64 {
        self.next = self
            .next
            .checked_add(1)
            .expect("scene edit ticket overflow");
        self.statuses.insert(self.next, SceneEditStatus::Pending);
        self.next
    }

    pub fn place(
        &mut self,
        slot: impl Into<String>,
        key: impl Into<String>,
        pose: Placement,
    ) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Place {
            id,
            slot: slot.into(),
            key: key.into(),
            pose,
            replace: false,
            seed: None,
        });
        id
    }

    pub fn replace(
        &mut self,
        slot: impl Into<String>,
        key: impl Into<String>,
        pose: Placement,
    ) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Place {
            id,
            slot: slot.into(),
            key: key.into(),
            pose,
            replace: true,
            seed: None,
        });
        id
    }

    /// Place a scene using an explicit seed for its root generator.
    pub fn place_seeded(
        &mut self,
        slot: impl Into<String>,
        key: impl Into<String>,
        pose: Placement,
        seed: u64,
    ) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Place {
            id,
            slot: slot.into(),
            key: key.into(),
            pose,
            replace: false,
            seed: Some(seed),
        });
        id
    }

    /// Replace an instance after resolving the new root recipe with this seed.
    pub fn replace_seeded(
        &mut self,
        slot: impl Into<String>,
        key: impl Into<String>,
        pose: Placement,
        seed: u64,
    ) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Place {
            id,
            slot: slot.into(),
            key: key.into(),
            pose,
            replace: true,
            seed: Some(seed),
        });
        id
    }

    pub fn remove(&mut self, slot: impl Into<String>) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Remove {
            id,
            slot: slot.into(),
        });
        id
    }

    pub fn cancel(&mut self, target: u64) -> u64 {
        let id = self.ticket();
        self.queue.push_back(Edit::Cancel { id, target });
        id
    }

    pub fn status(&self, id: u64) -> Option<&SceneEditStatus> {
        self.statuses.get(&id)
    }

    pub fn forget(&mut self, id: u64) -> Option<SceneEditStatus> {
        if self.statuses.get(&id) == Some(&SceneEditStatus::Pending) {
            None
        } else {
            self.statuses.remove(&id)
        }
    }

    pub(super) fn snapshot(&self, root_key: &str, content: [u8; 32]) -> SceneSnapshot {
        SceneSnapshot {
            revision: self.revision,
            root_key: root_key.into(),
            content,
            generated: self.root_generated.clone().unwrap_or_default(),
            placements: self
                .active
                .values()
                .map(|live| live.placement.clone())
                .collect(),
        }
    }
}
