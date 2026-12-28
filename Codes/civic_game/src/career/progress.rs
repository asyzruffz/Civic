use super::{Profession, Report};
use crate::{
    BagAction, BagError, GameData, Inventory, Stroke,
    quests::QuestLog,
    skills::{Skill, Toolkit},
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
    Practice,
    Collect,
    Release,
    Bag { revision: u64, action: BagAction },
    Work(Move),
    Operate { step: u8, input: Stroke },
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
    WrongTool,
    Storage(BagError),
    NeedCue,
    NoHiddenCue,
    AlreadyPolished,
    Incompatible,
    Spent,
    NoPair,
    TooLate,
}

impl From<BagError> for CareerError {
    fn from(error: BagError) -> Self {
        Self::Storage(error)
    }
}

impl CareerError {
    pub fn reason(self) -> String {
        match self {
            Self::Storage(e) => return e.message(),
            Self::Busy => "Finish your current assignment first.",
            Self::Locked => "Complete this placement first.",
            Self::Portfolio => "Finish your first placement with a Full result first.",
            Self::Path => "Unlock one of the listed professions first.",
            Self::Experience => "Earn more career XP.",
            Self::Mastery => "Reach Master in this profession.",
            Self::Unlearned => "Earn more practice in the source profession.",
            Self::Trained => "Already trained to rank II.",
            Self::Funds => "Earn more credits from jobs.",
            Self::Equipped => "Already equipped.",
            Self::Slots => "Remove a skill to free a slot.",
            Self::Missing => "This skill is not equipped.",
            Self::WrongTool => "Use the indicated object and its controls.",
            Self::NoJob => "There is no active assignment.",
            Self::NeedCue => "Inspect before responding.",
            Self::NoHiddenCue => "Requires a hidden cue.",
            Self::AlreadyPolished => "Quality bonus prepared.",
            Self::Incompatible => "Requires a compatible equipped skill.",
            Self::Spent => "Used this job.",
            Self::NoPair => "Requires the opening pair of requests.",
            Self::TooLate => "Too few turns left.",
        }
        .into()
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
    pub fn next(self, data: &GameData) -> Option<u32> {
        match self {
            Self::Apprentice => Some(data.rules.balance.skilled),
            Self::Skilled => Some(data.rules.balance.expert),
            Self::Expert => Some(data.rules.balance.master),
            Self::Master => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Component, Serialize, Deserialize)]
pub struct Career {
    pub active: Profession,
    pub xp: u32,
    pub credits: u32,
    pub reputation: u32,
    pub toolkit: Toolkit,
    pub job: Option<Assignment>,
    pub report: Option<Report>,
    pub(super) practice: BTreeMap<Profession, u32>,
    pub quests: QuestLog,
    pub(super) prepared: BTreeSet<(Profession, bool)>,
    pub inventory: Inventory,
    pub(super) learning: BTreeSet<Profession>,
}

impl Career {
    pub fn new(starter: Profession) -> Self {
        Self {
            active: starter,
            xp: 0,
            credits: 0,
            reputation: 0,
            toolkit: Toolkit::default(),
            job: None,
            report: None,
            practice: BTreeMap::new(),
            quests: QuestLog::default(),
            learning: BTreeSet::new(),
            prepared: BTreeSet::new(),
            inventory: Inventory::default(),
        }
    }

    /// List new placements before repeatable assignments, preserving catalog order.
    pub fn offers<'a>(&'a self, data: &'a GameData) -> impl Iterator<Item = Profession> + 'a {
        [true, false].into_iter().flat_map(move |placement| {
            data.professions().filter(move |&role| {
                (self.delivered(role) == 0) == placement && self.eligible(data, role).is_ok()
            })
        })
    }

    pub fn practice(&self, role: Profession) -> u32 {
        self.practice.get(&role).copied().unwrap_or_default()
    }

    pub fn rank(&self, data: &GameData, role: Profession) -> Rank {
        let balance = &data.rules.balance;
        match self.practice(role) {
            n if n < balance.skilled => Rank::Apprentice,
            n if n < balance.expert => Rank::Skilled,
            n if n < balance.master => Rank::Expert,
            _ => Rank::Master,
        }
    }

    pub fn learned(&self, data: &GameData, skill: Skill) -> bool {
        self.unlocked(skill.source) && self.practice(skill.source) >= skill.required(data)
    }

    pub fn delivered(&self, role: Profession) -> u32 {
        self.quests
            .record(role)
            .map_or(0, |record| record.delivered)
    }

    pub fn can_train(&self, data: &GameData, skill: Skill) -> Result<(), CareerError> {
        if !self.learned(data, skill)
            || self.practice(skill.source) < skill.training_requirement(data)
        {
            return Err(CareerError::Unlearned);
        }
        if self.toolkit.upgraded.contains(&skill) {
            return Err(CareerError::Trained);
        }
        if self.credits < data.rules.balance.training_cost {
            return Err(CareerError::Funds);
        }
        Ok(())
    }

    pub fn unlocked(&self, role: Profession) -> bool {
        role == self.active || self.delivered(role) > 0
    }

    pub fn eligible(&self, data: &GameData, role: Profession) -> Result<(), CareerError> {
        let profile = data.profile(role).ok_or(CareerError::Locked)?;
        if self.unlocked(role) {
            return Ok(());
        }
        if self.delivered(data.rules.starter) == 0 {
            return Err(CareerError::Portfolio);
        }
        if !profile.predecessors.iter().any(|p| self.unlocked(*p)) {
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
        if self.job.is_some()
            && !matches!(
                action,
                View | Work(_) | Release | Operate { .. } | Bag { .. }
            )
        {
            return Err(Busy);
        }
        match action {
            View => {}
            Bag { revision, action } => {
                if revision != self.inventory.revision() {
                    return Err(BagError::Stale.into());
                }
                let (stock, credits) = self.preview_bag(data, action)?;
                if let BagAction::Draw(id) = action
                    && let Some(job) = &mut self.job
                    && job.field.dispatch
                    && stock
                        .held()
                        .is_some_and(|i| i.owner == crate::Owner::Entrusted(job.role))
                {
                    job.field.cargo = Some(id);
                }
                self.inventory = stock;
                self.credits = credits;
            }
            Switch(role) => {
                if data.profile(role).is_none() || !self.unlocked(role) {
                    return Err(Locked);
                }
                self.inventory.change_role(data, role, None)?;
                self.active = role;
            }
            Train(skill) => {
                self.can_train(data, skill)?;
                self.credits -= data.rules.balance.training_cost;
                self.toolkit.upgraded.push(skill);
            }
            Equip(skill) => {
                if !self.learned(data, skill) {
                    return Err(Unlearned);
                }
                if self.toolkit.equipped.contains(&skill) {
                    return Err(Equipped);
                }
                if self.toolkit.equipped.len() >= data.rules.balance.slots {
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
                if kit == Kit::Master && self.rank(data, role) != Rank::Master {
                    return Err(Mastery);
                }
                self.start_work(data, Assignment::new(data, role, kit, now, draw))?;
                if self.unlocked(role) {
                    self.active = role;
                }
            }
            Practice | Collect => {
                if !data.uses_stations(self.active) {
                    return Err(WrongTool);
                }
                let mut job = Assignment::new(data, self.active, Kit::Loan, now, draw);
                job.field.routine = true;
                if action == Collect {
                    self.pickup(data).ok_or(WrongTool)?;
                    job.field.dispatch = true;
                    job.required = job.route(data).len() as u8;
                }
                self.start_work(data, job)?;
            }
            Release => {
                if !self.job.as_ref().is_some_and(|job| job.field.routine) {
                    return Err(WrongTool);
                }
                self.inventory.release();
                self.job = None;
            }
            Operate { step, input } => {
                self.operate_with_inventory(data, step, input)?;
                self.credit_field(data);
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
        self.inventory.release();
        if job.field.routine {
            return;
        }
        let mut report = self.preview(data, &job, job.outcome());
        report.expired = expired;
        self.quests.settle(data, role, report.outcome, expired);
        if report.outcome == Outcome::Full {
            self.active = role;
        }
        if job.inspected {
            self.learning.insert(role);
        }
        self.xp = self
            .xp
            .saturating_add(report.xp.saturating_sub(job.field.paid_xp));
        self.credits = self.credits.saturating_add(report.credits);
        self.reputation = self.reputation.saturating_add(report.reputation);
        let practice = self.practice.entry(role).or_default();
        *practice =
            practice.saturating_add(report.practice.saturating_sub(job.field.paid_practice));
        self.report = Some(report);
    }
}
