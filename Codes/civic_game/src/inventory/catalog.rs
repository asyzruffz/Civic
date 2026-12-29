use crate::{GameData, Profession, Task};
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Size {
    Small,
    Standard,
    Bulky,
    Oversized,
}

impl Size {
    pub fn spaces(self) -> u16 {
        match self {
            Self::Small => 1,
            Self::Standard => 2,
            Self::Bulky => 4,
            Self::Oversized => 8,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemDefinition {
    pub key: String,
    pub name: String,
    pub size: Size,
    pub model: String,
    #[serde(default)]
    pub loose: bool,
    #[serde(default)]
    pub sealed: bool,
    /// An optional personal packing recipe. Only loose supplies can be enclosed.
    #[serde(default)]
    pub contents: Vec<(String, u8)>,
    #[serde(default)]
    pub station: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Primary(Profession),
    Utility(Profession),
    Goods(String),
}

impl Kind {
    pub fn definition<'a>(&self, data: &'a GameData) -> Option<&'a ItemDefinition> {
        if let Self::Goods(key) = self {
            data.item(key)
        } else {
            None
        }
    }

    pub fn name<'a>(&self, data: &'a GameData) -> &'a str {
        match self {
            Self::Primary(role) => &role.profile(data).kit,
            Self::Utility(role) => &role.profile(data).utility,
            Self::Goods(key) => &data.item(key).unwrap().name,
        }
    }

    pub fn size(&self, data: &GameData) -> Size {
        match self {
            Self::Primary(_) => Size::Standard,
            Self::Utility(_) => Size::Small,
            Self::Goods(key) => data.item(key).unwrap().size,
        }
    }
}

impl GameData {
    pub fn item(&self, key: &str) -> Option<&ItemDefinition> {
        self.rules.items.iter().find(|d| d.key == key)
    }

    pub fn locker_site<'a>(&self, key: &'a str) -> Option<&'a str> {
        key.strip_prefix("locker.")
            .filter(|site| self.home_station(site))
    }

    pub fn workstation(&self, key: &str) -> bool {
        self.site(key).is_some_and(|s| s.task != Task::Response) && self.contact(key).is_none()
    }

    pub fn home_station(&self, key: &str) -> bool {
        self.professions()
            .any(|r| self.uses_stations(r) && r.profile(self).route[0] == key)
    }
}
