//! One solo assignment. Only the current observation is exposed to the player.
use crate::{
    FieldWork, GameData,
    career::{CareerError, Profession},
    skills::{Effect, Skill, Target, Toolkit},
};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kit {
    #[default]
    Loan,
    Compact,
    Master,
}

impl Kit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Loan => "Loan kit",
            Self::Compact => "Compact kit",
            Self::Master => "Master kit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Move {
    Inspect,
    Respond(u8),
    Anticipate(u8),
    Polish,
    Use(Skill),
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Full,
    Partial,
    Deferred,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Assignment {
    pub field: FieldWork,
    pub role: Profession,
    pub kit: Kit,
    pub deadline: u64,
    pub required: u8,
    pub target: Target,
    pub turns: u8,
    pub done: u8,
    pub cue: Option<u8>,
    pub previous: Option<u8>,
    pub quality: bool,
    pub grouped: bool,
    pub inspected: bool,
    pub missed: bool,
    pub used: Vec<Skill>,
}

impl Assignment {
    const ENCORE_TURNS: u8 = 3;
    // Leave room in the turn counter for at least one stop and all equipped Encores.
    pub(crate) const MAX_SLOTS: usize = (u8::MAX as usize - 4) / Self::ENCORE_TURNS as usize;

    pub(crate) fn max_stops(slots: usize) -> usize {
        (usize::from(u8::MAX) - slots * usize::from(Self::ENCORE_TURNS)) / 4
    }

    pub fn new(data: &GameData, role: Profession, kit: Kit, now: u64, draw: u8) -> Self {
        Self {
            role,
            kit,
            field: FieldWork {
                seed: draw,
                ..Default::default()
            },
            deadline: now.saturating_add(data.rules.window_seconds),
            required: Self::required(data, role),
            target: role.profile(data).target,
            turns: Self::budget(data, role, kit),
            done: 0,
            cue: (!data.uses_stations(role))
                .then(|| draw % role.profile(data).decisions.len() as u8),
            previous: None,
            quality: false,
            grouped: false,
            inspected: false,
            missed: false,
            used: Vec::new(),
        }
    }

    pub fn required(data: &GameData, role: Profession) -> u8 {
        role.profile(data).route.len() as u8
    }

    pub fn budget(data: &GameData, role: Profession, kit: Kit) -> u8 {
        // First cue is free. Every other cue costs two turns to inspect.
        4 * Self::required(data, role) - 2
            + match kit {
                Kit::Loan => 1,
                Kit::Compact => 0,
                Kit::Master => 2,
            }
    }

    /// Successful responses advance through the authored route. Turn-in always belongs to the issuer.
    pub fn destination<'a>(&self, data: &'a GameData) -> &'a str {
        let profile = self.role.profile(data);
        if self.turns == 0 {
            return &profile.contact;
        }
        self.route(data)
            .get(self.done as usize)
            .map_or(&profile.contact, String::as_str)
    }

    pub fn outcome(&self) -> Outcome {
        if self.done == self.required {
            Outcome::Full
        } else if self.done >= self.required.div_ceil(2) {
            Outcome::Partial
        } else {
            Outcome::Deferred
        }
    }

    pub fn paired(&self, data: &GameData) -> bool {
        self.required > 1 && self.target.definition(data).paired && self.done == 0
    }

    pub fn cost(
        &self,
        data: &GameData,
        action: Move,
        toolkit: &Toolkit,
    ) -> Result<u8, CareerError> {
        use CareerError::*;
        if self.field.routine || (data.uses_stations(self.role) && action != Move::Close) {
            return Err(WrongTool);
        }
        let choices = self.role.profile(data).decisions.len();
        match action {
            Move::Close => return Ok(0),
            Move::Respond(choice) if usize::from(choice) >= choices || self.cue.is_none() => {
                return Err(NeedCue);
            }
            Move::Anticipate(choice)
                if usize::from(choice) >= choices
                    || self.previous == Some(choice)
                    || self.cue.is_some()
                    || self.outcome() == Outcome::Full =>
            {
                return Err(NoHiddenCue);
            }
            Move::Inspect if self.cue.is_some() || self.outcome() == Outcome::Full => {
                return Err(NoHiddenCue);
            }
            Move::Polish if self.quality => return Err(AlreadyPolished),
            Move::Use(skill) => {
                if !toolkit.equipped.contains(&skill) || !skill.compatible(data, self.role) {
                    return Err(Incompatible);
                }
                if self.used.contains(&skill) {
                    return Err(Spent);
                }
                match skill.effect(data) {
                    Effect::Insight if self.cue.is_some() || self.outcome() == Outcome::Full => {
                        return Err(NoHiddenCue);
                    }
                    Effect::Group if !self.paired(data) || self.grouped => return Err(NoPair),
                    Effect::Finish if self.quality => return Err(AlreadyPolished),
                    _ => {}
                }
            }
            _ => {}
        }
        let cost = match action {
            Move::Use(skill) => toolkit.cost(skill),
            Move::Anticipate(_) => 3,
            _ => 2,
        };
        if self.turns < cost {
            return Err(TooLate);
        }
        Ok(cost)
    }

    /// Returns true when this turn closes the assignment.
    pub(crate) fn play(
        &mut self,
        data: &GameData,
        action: Move,
        toolkit: &Toolkit,
        draw: u8,
    ) -> Result<bool, CareerError> {
        let cost = self.cost(data, action, toolkit)?;
        self.turns -= cost;
        self.missed = false;
        match action {
            Move::Close => return Ok(true),
            Move::Respond(choice) | Move::Anticipate(choice) => {
                if self.cue.is_none() {
                    self.cue = Some(self.next_cue(data, draw));
                }
                if self.cue == Some(choice) {
                    self.done += 1;
                    self.previous = self.cue.take();
                    if self.grouped {
                        self.grouped = false;
                        self.reveal(data, draw);
                    }
                } else {
                    self.missed = true;
                }
            }
            Move::Inspect => self.reveal(data, draw),
            Move::Polish => self.quality = true,
            Move::Use(skill) => {
                self.used.push(skill);
                match skill.effect(data) {
                    Effect::Insight => self.reveal(data, draw),
                    Effect::Group => self.grouped = true,
                    Effect::Encore => self.turns += Self::ENCORE_TURNS,
                    Effect::Finish => self.quality = true,
                }
            }
        }
        Ok(false)
    }

    fn reveal(&mut self, data: &GameData, draw: u8) {
        self.inspected = true;
        self.cue = Some(self.next_cue(data, draw));
    }

    fn next_cue(&self, data: &GameData, draw: u8) -> u8 {
        // The next customer or scene beat always changes the decision.
        let choices = self.role.profile(data).decisions.len();
        ((usize::from(self.previous.unwrap_or_default()) + 1 + usize::from(draw) % (choices - 1))
            % choices) as u8
    }
}
