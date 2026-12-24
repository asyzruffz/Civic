use super::{Career, Profession};
use crate::{
    GameData,
    work::{Assignment, Kit, Outcome},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub role: Profession,
    pub outcome: Outcome,
    pub expired: bool,
    pub placement: bool,
    pub quality: bool,
    pub xp: u32,
    pub credits: u32,
    pub story_bonus: u32,
    pub practice: u32,
    pub reputation: u32,
}

impl Career {
    pub fn learning_available(&self, role: Profession) -> bool {
        !self.learning.contains(&role)
    }

    pub fn preview(&self, data: &GameData, job: &Assignment, outcome: Outcome) -> Report {
        let role = job.role;
        let placement = self.delivered(role) == 0;
        let quality = job.quality && outcome == Outcome::Full;
        let bonus = u32::from(quality);
        let balance = &data.rules.balance;
        let base = balance.base + u32::from(role.profile(data).stage) * balance.stage_increment;
        let pay = base + u32::from(job.kit == Kit::Compact) * balance.compact_bonus;
        let (xp, credits, practice, reputation) = match outcome {
            Outcome::Full => (
                base + balance.quality.xp * bonus,
                pay + balance.quality.credits * bonus,
                balance.practice + balance.quality.practice * bonus,
                balance.reputation + balance.quality.reputation * bonus,
            ),
            Outcome::Partial => (
                base / 2,
                pay / 2,
                if self.unlocked(role) {
                    balance.practice / 2
                } else {
                    0
                },
                balance.reputation / 2,
            ),
            Outcome::Deferred => (
                if job.inspected && self.learning_available(role) {
                    balance.learning_xp
                } else {
                    0
                },
                0,
                0,
                0,
            ),
        };
        let story_bonus = if outcome == Outcome::Full {
            self.quests.bonus(data, role)
        } else {
            0
        };
        Report {
            role,
            placement,
            quality,
            expired: false,
            outcome,
            xp,
            credits: credits + story_bonus,
            story_bonus,
            practice,
            reputation,
        }
    }
}
