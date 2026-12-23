use super::{Profession, Report};
use crate::GameData;
use crate::{
    quests::QuestLog,
    skills::{SLOTS, Skill, TRAINING_COST, Toolkit},
    work::{Assignment, Kit, Move, Outcome},
};
use bevy::prelude::Component;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CareerAction {
    View,
    Switch(Profession),
    Equip(Skill),
    Train(Skill),
    Remove(Skill),
    Begin(Profession, Kit),
    Work(Move),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CareerError {
    Busy,
    Locked,
    Portfolio,
    Path,
    Experience,
    Mastery,
    Unlearned,
    Trained,
    Funds,
    Equipped,
    Slots,
    Missing,
    NoJob,
    NeedCue,
    NoHiddenCue,
    AlreadyPolished,
    Incompatible,
    Spent,
    NoPair,
    TooLate,
}

impl CareerError {
    pub fn reason(self) -> &'static str {
        match self {
            Self::Busy => "Finish your current assignment first.",
            Self::Locked => "Complete this placement first.",
            Self::Portfolio => "Finish Welcome day with a Full result first.",
            Self::Path => "Unlock one of the listed professions first.",
            Self::Experience => "Earn more career XP.",
            Self::Mastery => "Reach Master in this profession.",
            Self::Unlearned => "Earn more practice in the source profession.",
            Self::Trained => "Already trained to rank II.",
            Self::Funds => "Earn more credits from jobs.",
            Self::Equipped => "Already equipped.",
            Self::Slots => "Remove a skill to free a slot.",
            Self::Missing => "This skill is not equipped.",
            Self::NoJob => "There is no active assignment.",
            Self::NeedCue => "Inspect before responding.",
            Self::NoHiddenCue => "Requires a hidden cue.",
            Self::AlreadyPolished => "Quality bonus prepared.",
            Self::Incompatible => "Requires a compatible equipped skill.",
            Self::Spent => "Used this job.",
            Self::NoPair => "Requires the opening pair of requests.",
            Self::TooLate => "Too few turns left.",
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Rank {
    Apprentice,
    Skilled,
    Expert,
    Master,
}

impl Rank {
    pub fn next(self) -> Option<u32> {
        match self {
            Self::Apprentice => Some(10),
            Self::Skilled => Some(30),
            Self::Expert => Some(60),
            Self::Master => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Component, Serialize, Deserialize)]
pub struct Career {
    pub active: Profession,
    pub xp: u32,
    pub credits: u32,
    pub reputation: u32,
    pub toolkit: Toolkit,
    pub job: Option<Assignment>,
    pub report: Option<Report>,
    practice: BTreeMap<Profession, u32>,
    pub quests: QuestLog,
    pub(super) learning: BTreeSet<Profession>,
}

impl Career {
    pub fn practice(&self, role: Profession) -> u32 {
        self.practice.get(&role).copied().unwrap_or_default()
    }

    pub fn rank(&self, role: Profession) -> Rank {
        match self.practice(role) {
            0..10 => Rank::Apprentice,
            10..30 => Rank::Skilled,
            30..60 => Rank::Expert,
            _ => Rank::Master,
        }
    }

    pub fn learned(&self, skill: Skill) -> bool {
        self.unlocked(skill.source) && self.practice(skill.source) >= skill.required()
    }

    pub fn delivered(&self, role: Profession) -> u32 {
        self.quests
            .record(role)
            .map_or(0, |record| record.delivered)
    }

    pub fn can_train(&self, skill: Skill) -> Result<(), CareerError> {
        if !self.learned(skill) || self.practice(skill.source) < skill.training_requirement() {
            return Err(CareerError::Unlearned);
        }
        if self.toolkit.upgraded.contains(&skill) {
            return Err(CareerError::Trained);
        }
        if self.credits < TRAINING_COST {
            return Err(CareerError::Funds);
        }
        Ok(())
    }

    pub fn unlocked(&self, role: Profession) -> bool {
        role == Profession::Student || self.delivered(role) > 0
    }

    pub fn eligible(&self, data: &GameData, role: Profession) -> Result<(), CareerError> {
        if self.unlocked(role) {
            return Ok(());
        }
        if self.delivered(Profession::Student) == 0 {
            return Err(CareerError::Portfolio);
        }
        if !role
            .profile(data)
            .predecessors
            .iter()
            .any(|p| self.unlocked(*p))
        {
            return Err(CareerError::Path);
        }
        if self.xp < role.threshold(data) {
            return Err(CareerError::Experience);
        }
        Ok(())
    }

    pub fn expire(&mut self, data: &GameData, now: u64) -> bool {
        if self.job.as_ref().is_some_and(|job| now >= job.deadline) {
            self.close(data, true);
            return true;
        }
        false
    }

    pub fn apply(
        &mut self,
        data: &GameData,
        action: CareerAction,
        now: u64,
        draw: u8,
    ) -> Result<(), CareerError> {
        use CareerAction::*;
        use CareerError::*;
        if self.expire(data, now) {
            return Ok(());
        }
        if self.job.is_some() && !matches!(action, View | Work(_)) {
            return Err(Busy);
        }
        match action {
            View => {}
            Switch(role) => {
                if !self.unlocked(role) {
                    return Err(Locked);
                }
                self.active = role;
            }
            Train(skill) => {
                self.can_train(skill)?;
                self.credits -= TRAINING_COST;
                self.toolkit.upgraded.push(skill);
            }
            Equip(skill) => {
                if !self.learned(skill) {
                    return Err(Unlearned);
                }
                if self.toolkit.equipped.contains(&skill) {
                    return Err(Equipped);
                }
                if self.toolkit.equipped.len() >= SLOTS {
                    return Err(Slots);
                }
                self.toolkit.equipped.push(skill);
            }
            Remove(skill) => {
                let index = self
                    .toolkit
                    .equipped
                    .iter()
                    .position(|s| *s == skill)
                    .ok_or(Missing)?;
                self.toolkit.equipped.remove(index);
            }
            Begin(role, kit) => {
                self.eligible(data, role)?;
                if kit == Kit::Master && self.rank(role) != Rank::Master {
                    return Err(Mastery);
                }
                if self.unlocked(role) {
                    self.active = role;
                }
                self.job = Some(Assignment::new(data, role, kit, now, draw));
                self.report = None;
            }
            Work(action) => {
                if self
                    .job
                    .as_mut()
                    .ok_or(NoJob)?
                    .play(data, action, &self.toolkit, draw)?
                {
                    self.close(data, false);
                }
            }
        }
        Ok(())
    }

    fn close(&mut self, data: &GameData, expired: bool) {
        let job = self.job.take().expect("closing an active assignment");
        let role = job.role;
        let mut report = self.preview(data, &job, job.outcome());
        report.expired = expired;
        self.quests.settle(data, role, report.outcome, expired);
        if report.outcome == Outcome::Full {
            self.active = role;
        }
        if job.inspected {
            self.learning.insert(role);
        }
        self.xp += report.xp;
        self.credits += report.credits;
        self.reputation += report.reputation;
        *self.practice.entry(role).or_default() += report.practice;
        self.report = Some(report);
    }
}
