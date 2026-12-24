use crate::{GameData, Profession};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Story(pub u32);

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    pub id: Story,
    pub title: String,
    pub requester: String,
    pub goal: String,
    pub steps: Vec<Profession>,
    #[serde(default)]
    pub alternatives: BTreeMap<usize, Profession>,
    pub conclusion: String,
}

impl Brief {
    pub fn choices(&self, index: usize) -> impl Iterator<Item = Profession> + use<> {
        self.steps
            .get(index)
            .copied()
            .into_iter()
            .chain(self.alternatives.get(&index).copied())
    }
}

impl Story {
    pub fn brief(self, data: &GameData) -> &Brief {
        &data.stories[&self]
    }
}
