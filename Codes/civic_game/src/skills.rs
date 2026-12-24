//! Skills are identified by source profession and practice milestone.
use crate::{GameData, Profession};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Toolkit {
    pub equipped: Vec<Skill>,
    pub upgraded: Vec<Skill>,
}

impl Toolkit {
    pub fn cost(&self, skill: Skill) -> u8 {
        u8::from(!self.upgraded.contains(&skill))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Target(pub u32);

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TargetDefinition {
    pub label: String,
    pub shortcut: String,
    pub paired: bool,
}

impl Target {
    pub fn definition(self, data: &GameData) -> &TargetDefinition {
        &data.rules.targets[&self]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Effect {
    Insight,
    Group,
    Encore,
    Finish,
}

impl Effect {
    pub fn description(self) -> &'static str {
        match self {
            Self::Insight => "Reveal a hidden cue.",
            Self::Group => "Match the first request to reveal the next stop’s cue for free.",
            Self::Encore => "Recover 3 work turns.",
            Self::Finish => "Prepare the quality bonus.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skill {
    pub source: Profession,
    pub milestone: Milestone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Milestone {
    Skilled,
    Expert,
}

impl Skill {
    pub fn pair(source: Profession) -> [Self; 2] {
        [Milestone::Skilled, Milestone::Expert].map(|milestone| Self { source, milestone })
    }

    pub fn required(self, data: &GameData) -> u32 {
        match self.milestone {
            Milestone::Skilled => data.rules.balance.skilled,
            Milestone::Expert => data.rules.balance.expert,
        }
    }

    pub fn name(self, data: &GameData) -> &str {
        &self.source.profile(data).skills[self.milestone as usize].0
    }

    pub fn training_requirement(self, data: &GameData) -> u32 {
        self.required(data) + data.rules.balance.extra_practice
    }

    pub fn effect(self, data: &GameData) -> Effect {
        self.source.profile(data).skills[self.milestone as usize].1
    }

    pub fn compatible(self, data: &GameData, job: Profession) -> bool {
        self.source.profile(data).target == job.profile(data).target
    }
}
