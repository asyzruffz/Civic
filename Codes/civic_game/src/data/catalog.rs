use crate::{AssetRoot, Brief, Profession, Profile, Story};
use bevy::prelude::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contact {
    pub key: String,
    pub name: String,
    pub greeting: String,
    pub returning: String,
    pub hand_in: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Site {
    pub key: String,
    pub name: String,
    pub instruction: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Market {
    pub location: String,
    pub thresholds: [u32; 4],
    pub window_seconds: u64,
    pub story_bonus: u32,
    pub contacts: Vec<Contact>,
    pub sites: Vec<Site>,
}

#[derive(Resource, Debug, Serialize)]
pub struct GameData {
    pub market: Market,
    pub(crate) professions: BTreeMap<Profession, Profile>,
    pub(crate) stories: BTreeMap<Story, Brief>,
}

impl GameData {
    pub fn load(root: &AssetRoot) -> Result<Self, String> {
        let dir = root.path().join("Data");
        let profiles: Vec<Profile> = read(&dir.join("professions.ron"))?;
        let briefs: Vec<Brief> = read(&dir.join("stories.ron"))?;
        let mut data = Self {
            market: read(&dir.join("market.ron"))?,
            professions: BTreeMap::new(),
            stories: BTreeMap::new(),
        };
        for p in profiles {
            let id = p.id;
            if data.professions.insert(id, p).is_some() {
                return Err(format!("professions.ron: duplicate {id:?}"));
            }
        }
        for b in briefs {
            let id = b.id;
            if data.stories.insert(id, b).is_some() {
                return Err(format!("stories.ron: duplicate {id:?}"));
            }
        }
        data.validate()?;
        Ok(data)
    }

    pub fn contact(&self, key: &str) -> Option<&Contact> {
        self.market.contacts.iter().find(|c| c.key == key)
    }

    pub fn site(&self, key: &str) -> Option<&Site> {
        self.market.sites.iter().find(|s| s.key == key)
    }

    pub fn name(&self, key: &str) -> Option<&str> {
        self.contact(key)
            .map(|c| c.name.as_str())
            .or_else(|| self.site(key).map(|s| s.name.as_str()))
    }
}

fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    ron::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
