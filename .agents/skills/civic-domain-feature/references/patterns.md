# Civic domain patterns

These are illustrative Rust patterns, not existing Civic APIs. Confirm the current feature design, dependency versions, and persistence boundary before adapting them. They are inspired by [Emergence manifests](https://github.com/Leafwing-Studios/Emergence/blob/1dc8ab5050739f8047f24c7a3f60ab091cd46888/emergence_lib/src/asset_management/manifest/mod.rs), [Emergence item slots](https://github.com/Leafwing-Studios/Emergence/blob/1dc8ab5050739f8047f24c7a3f60ab091cd46888/emergence_lib/src/items/slot.rs), and [Shanty Quest stages](https://github.com/jabuwu/shanty-quest/blob/d1fcd2749d87c45afda19242d98c42f164962b55/src/game/quests/ringo/mod.rs).

## Typed definitions and validation

Use different ID types to prevent mixing domains, and validate references before constructing runtime-ready definitions:

```rust
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ProfessionId(pub String);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct JobId(pub String);

pub struct RawJob {
    pub id: String,
    pub profession: String,
}

pub struct JobDefinition {
    pub id: JobId,
    pub profession: ProfessionId,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ContentError {
    DuplicateJob(JobId),
    UnknownProfession(ProfessionId),
}

pub fn validate_jobs(
    raw_jobs: Vec<RawJob>,
    professions: &HashSet<ProfessionId>,
) -> Result<Vec<JobDefinition>, ContentError> {
    let mut seen = HashSet::new();
    let mut jobs = Vec::new();

    for raw in raw_jobs {
        let id = JobId(raw.id);
        let profession = ProfessionId(raw.profession);
        if !seen.insert(id.clone()) {
            return Err(ContentError::DuplicateJob(id));
        }
        if !professions.contains(&profession) {
            return Err(ContentError::UnknownProfession(profession));
        }
        jobs.push(JobDefinition { id, profession });
    }
    Ok(jobs)
}
```

Add context such as source file and field when integrating with a loader. Persistent IDs need a migration policy; display names and unstable hashes are not substitutes for stable identity.

## Local mutation with an explicit failure

```rust
pub struct ItemSlot {
    count: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InsufficientItems {
    pub available: u32,
    pub requested: u32,
}

impl ItemSlot {
    pub fn remove(&mut self, amount: u32) -> Result<(), InsufficientItems> {
        if amount > self.count {
            return Err(InsufficientItems {
                available: self.count,
                requested: amount,
            });
        }
        self.count -= amount;
        Ok(())
    }
}
```

The count is unchanged on failure. This is not a transaction across inventory, wallet, and persistence records; use coordinated durable settlement for those operations.

## Explicit state transitions

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Available,
    Accepted,
    Complete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Accept,
    Finish,
}

pub fn transition(stage: Stage, action: Action) -> Option<Stage> {
    match (stage, action) {
        (Stage::Available, Action::Accept) => Some(Stage::Accepted),
        (Stage::Accepted, Action::Finish) => Some(Stage::Complete),
        _ => None,
    }
}
```

Callers must check eligibility and authority before applying the result. Use a richer model where the feature has branches, shared outcomes, concurrency, or persistence; a linear enum is an example, not a required quest architecture.
