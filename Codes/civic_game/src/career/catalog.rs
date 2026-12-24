use crate::{
    GameData,
    skills::{Effect, Target},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Profession(pub u32);

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: Profession,
    #[serde(skip_serializing)]
    pub icon: String,
    pub contact: String,
    pub route: Vec<String>,
    pub name: String,
    pub stage: u8,
    pub predecessors: Vec<Profession>,
    pub placement: String,
    pub job: String,
    pub output: String,
    pub kit: String,
    pub target: Target,
    pub inspect: String,
    pub decisions: Vec<(String, String)>,
    pub skills: [(String, Effect); 2],
}

impl Profession {
    pub fn profile(self, data: &GameData) -> &Profile {
        &data.professions[&self]
    }

    pub fn threshold(self, data: &GameData) -> u32 {
        data.rules.thresholds[self.profile(data).stage as usize]
    }

    pub fn successors(self, data: &GameData) -> impl Iterator<Item = Self> + '_ {
        data.professions()
            .filter(move |p| p.profile(data).predecessors.contains(&self))
    }
}
