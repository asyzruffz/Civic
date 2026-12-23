use super::Story;
use crate::{career::Profession, work::Outcome};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use crate::GameData;

/// Keep one record per work line so repeating a contract does not grow the snapshot.
#[derive(Debug, PartialEq, Eq, Clone, Serialize, Deserialize)]
pub struct Record {
    pub delivered: u32,
    pub outcome: Outcome,
    pub expired: bool,
}

#[derive(Debug, PartialEq, Eq, Clone, Default, Serialize, Deserialize)]
pub struct QuestLog {
    records: BTreeMap<Profession, Record>,
    handoffs: BTreeMap<Story, Vec<Profession>>,
}

impl QuestLog {
    pub fn record(&self, role: Profession) -> Option<&Record> {
        self.records.get(&role)
    }

    pub fn handoffs(&self, story: Story) -> &[Profession] {
        self.handoffs.get(&story).map_or(&[], Vec::as_slice)
    }

    pub fn next(&self, data: &GameData, story: Story) -> impl Iterator<Item = Profession> {
        let brief = story.brief(data);
        let index = self.handoffs(story).len();
        brief
            .steps
            .get(index)
            .copied()
            .into_iter()
            .chain(brief.alternate_middle.filter(|_| index == 1))
    }

    pub fn advances<'a>(
        &'a self,
        data: &'a GameData,
        role: Profession,
    ) -> impl Iterator<Item = Story> + 'a {
        Story::ALL
            .into_iter()
            .filter(move |&story| self.next(data, story).any(|r| r == role))
    }

    pub fn bonus(&self, data: &GameData, role: Profession) -> u32 {
        self.advances(data, role)
            .filter(|&story| self.handoffs(story).len() + 1 == story.brief(data).steps.len())
            .count() as u32
            * data.market.story_bonus
    }

    pub(crate) fn settle(
        &mut self,
        data: &GameData,
        role: Profession,
        outcome: Outcome,
        expired: bool,
    ) {
        let record = self.records.entry(role).or_insert(Record {
            delivered: 0,
            outcome,
            expired,
        });
        record.outcome = outcome;
        record.expired = expired;
        if outcome == Outcome::Full {
            record.delivered += 1;
            for story in self.advances(data, role).collect::<Vec<_>>() {
                self.handoffs.entry(story).or_default().push(role);
            }
        }
    }
}
