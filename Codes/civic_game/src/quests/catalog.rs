use crate::{GameData, Profession};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Story {
    Showcase,
    NightMarket,
    SafePassage,
    Wayfinding,
    LocalNews,
    Outreach,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    pub id: Story,
    pub title: String,
    pub requester: String,
    pub goal: String,
    pub steps: [Profession; 3],
    pub alternate_middle: Option<Profession>,
    pub conclusion: String,
}

impl Story {
    pub const ALL: [Self; 6] = [
        Self::Showcase,
        Self::NightMarket,
        Self::SafePassage,
        Self::Wayfinding,
        Self::LocalNews,
        Self::Outreach,
    ];

    pub fn brief(self, data: &GameData) -> &Brief {
        &data.stories[&self]
    }
}
