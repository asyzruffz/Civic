use crate::{
    GameData,
    skills::{Effect, Target},
};
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum Profession {
    #[default]
    Student,
    Musician,
    Cook,
    Paramedic,
    Technician,
    Clerk,
    Courier,
    Actor,
    EventPlanner,
    Designer,
    Journalist,
    Firefighter,
    Doctor,
    Electrician,
    Dispatcher,
    Accountant,
    SocialWorker,
    Entertainer,
    Producer,
    Entrepreneur,
    PoliceOfficer,
    Engineer,
    Inventor,
    Politician,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub id: Profession,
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
    pub decisions: [(String, String); 3],
    pub skills: [(String, Effect); 2],
}

impl Profession {
    pub const ALL: &'static [Self] = &[
        Self::Student,
        Self::Musician,
        Self::Cook,
        Self::Paramedic,
        Self::Technician,
        Self::Clerk,
        Self::Courier,
        Self::Actor,
        Self::EventPlanner,
        Self::Designer,
        Self::Journalist,
        Self::Firefighter,
        Self::Doctor,
        Self::Electrician,
        Self::Dispatcher,
        Self::Accountant,
        Self::SocialWorker,
        Self::Entertainer,
        Self::Producer,
        Self::Entrepreneur,
        Self::PoliceOfficer,
        Self::Engineer,
        Self::Inventor,
        Self::Politician,
    ];

    pub fn profile(self, data: &GameData) -> &Profile {
        &data.professions[&self]
    }

    pub fn threshold(self, data: &GameData) -> u32 {
        data.market.thresholds[self.profile(data).stage as usize]
    }

    pub fn successors(self, data: &GameData) -> impl Iterator<Item = Self> + '_ {
        Self::ALL
            .iter()
            .copied()
            .filter(move |p| p.profile(data).predecessors.contains(&self))
    }
}
