//! Skills are identified by source profession and practice milestone.
use crate::{GameData, Profession};
use serde::{Deserialize, Serialize};

pub const SLOTS: usize = 3;
pub const TRAINING_COST: u32 = 60;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Target {
    Audience,
    Requests,
    Routes,
    Records,
    Systems,
    Support,
}

impl Target {
    pub fn shortcut(self) -> &'static str {
        match self {
            Self::Audience => "Improvise the next beat",
            Self::Requests => "Prepare the next order",
            Self::Routes => "Commit to an early route",
            Self::Records => "Draft the next decision",
            Self::Systems => "Apply a quick fix",
            Self::Support => "Anticipate the next need",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Audience => "audience or partner cues",
            Self::Requests => "service requests",
            Self::Routes => "access routes",
            Self::Records => "records",
            Self::Systems => "systems",
            Self::Support => "resident needs",
        }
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

    pub fn required(self) -> u32 {
        match self.milestone {
            Milestone::Skilled => 10,
            Milestone::Expert => 30,
        }
    }

    pub fn name(self, data: &GameData) -> &str {
        &self.source.profile(data).skills[self.milestone as usize].0
    }

    pub fn training_requirement(self) -> u32 {
        self.required() + 10
    }

    pub fn effect(self, data: &GameData) -> Effect {
        self.source.profile(data).skills[self.milestone as usize].1
    }

    pub fn compatible(self, data: &GameData, job: Profession) -> bool {
        self.source.profile(data).target == job.profile(data).target
    }
}
