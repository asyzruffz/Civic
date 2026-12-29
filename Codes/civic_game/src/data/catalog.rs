use crate::{AssetRoot, Brief, Profession, Profile, Story, Target, TargetDefinition, Task};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    #[serde(default)]
    pub shared_site: bool,
    pub key: String,
    pub name: String,
    pub greeting: String,
    pub returning: String,
    pub hand_in: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    #[serde(default)]
    pub task: Task,
    #[serde(default)]
    pub needs: String,
    #[serde(default)]
    pub produces: String,
    #[serde(default)]
    pub result: String,
    pub key: String,
    pub name: String,
    pub instruction: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QualityBonus {
    pub xp: u32,
    pub credits: u32,
    pub practice: u32,
    pub reputation: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CareerBalance {
    pub skilled: u32,
    pub expert: u32,
    pub master: u32,
    pub training_cost: u32,
    pub extra_practice: u32,
    pub slots: usize,
    pub base: u32,
    pub stage_increment: u32,
    pub compact_bonus: u32,
    pub learning_xp: u32,
    pub practice: u32,
    pub reputation: u32,
    pub quality: QualityBonus,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CareerRules {
    pub balance: CareerBalance,
    pub location: String,
    pub thresholds: Vec<u32>,
    pub starter: Profession,
    pub board: String,
    pub targets: BTreeMap<Target, TargetDefinition>,
    pub window_seconds: u64,
    pub story_bonus: u32,
    pub contacts: Vec<Contact>,
    pub sites: Vec<Site>,
    #[serde(default)]
    pub items: Vec<crate::ItemDefinition>,
}

#[derive(Resource, Debug, Serialize)]
pub struct GameData {
    pub rules: CareerRules,
    pub(crate) professions: BTreeMap<Profession, Profile>,
    pub(crate) stories: BTreeMap<Story, Brief>,
}

impl GameData {
    pub fn load(root: &AssetRoot) -> Result<Self, String> {
        let manifest = root.manifest()?;
        let profiles: Vec<Profile> = manifest.read("professions")?;
        let briefs: Vec<Brief> = manifest.read("stories")?;
        let mut data = Self {
            rules: manifest.read("rules")?,
            professions: BTreeMap::new(),
            stories: BTreeMap::new(),
        };
        for p in profiles {
            let id = p.id;
            if data.professions.insert(id, p).is_some() {
                return Err(format!("professions: duplicate {id:?}"));
            }
        }
        for b in briefs {
            let id = b.id;
            if data.stories.insert(id, b).is_some() {
                return Err(format!("stories: duplicate {id:?}"));
            }
        }
        data.validate()?;
        Ok(data)
    }

    pub fn professions(&self) -> impl ExactSizeIterator<Item = Profession> + '_ {
        self.professions.keys().copied()
    }

    pub fn stories(&self) -> impl ExactSizeIterator<Item = Story> + '_ {
        self.stories.keys().copied()
    }

    pub fn profile(&self, id: Profession) -> Option<&Profile> {
        self.professions.get(&id)
    }

    pub fn uses_stations(&self, role: Profession) -> bool {
        role.profile(self)
            .route
            .first()
            .and_then(|key| self.site(key))
            .is_some_and(|s| s.task != Task::Response)
    }

    pub fn contact(&self, key: &str) -> Option<&Contact> {
        self.rules.contacts.iter().find(|c| c.key == key)
    }

    pub fn site(&self, key: &str) -> Option<&Site> {
        self.rules.sites.iter().find(|s| s.key == key)
    }

    pub fn name(&self, key: &str) -> Option<&str> {
        self.contact(key)
            .map(|c| c.name.as_str())
            .or_else(|| self.site(key).map(|s| s.name.as_str()))
            .or_else(|| self.locker_site(key).map(|_| "Personal locker"))
    }
}
