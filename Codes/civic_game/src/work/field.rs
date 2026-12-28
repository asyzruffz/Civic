//! Physical work is a sequence of changes at authored sites. A client can
//! request one motion, never submit a completed puzzle or choose its result.
use super::Assignment;
use crate::{CareerError, Effect, GameData, Site, Toolkit};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Task {
    #[default]
    Response,
    Take,
    Hand,
    Meet,
    Play,
    Route,
    Fit,
    Balance,
    Pair,
}

impl Task {
    pub fn manual(self) -> bool {
        matches!(
            self,
            Self::Play | Self::Route | Self::Fit | Self::Balance | Self::Pair
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stroke {
    Use,
    Utility,
    Left,
    Up,
    Right,
    Down,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldWork {
    pub tool: Option<crate::Utility>,
    pub assist: crate::UtilityState,
    pub routine: bool,
    pub dispatch: bool,
    pub preparation: bool,
    pub paid_practice: u32,
    pub paid_xp: u32,
    pub cargo: Option<crate::ItemId>,
    pub accepted: Option<crate::ItemId>,
    pub extra: u8,
    pub site_used: u8,
    pub personal_used: u8,
    pub borrowed: bool,
    pub seed: u8,
    pub cursor: u8,
    pub errors: u8,
}

impl FieldWork {
    pub const RESULT_XP: u32 = 10;

    pub fn phrase(&self) -> [Stroke; 5] {
        use Stroke::*;
        let notes = [Left, Up, Right, Down];
        let n = usize::from(self.seed);
        let lead = if self.tool == Some(crate::Utility::Loop) && self.assist.linked {
            usize::from(self.seed.wrapping_sub(37))
        } else {
            n
        };
        [
            notes[lead % 4],
            notes[(lead + 1) % 4],
            notes[n / 4 % 4],
            notes[n % 4],
            notes[(n + 3) % 4],
        ]
    }

    pub fn goal(&self, task: Task) -> u8 {
        match task {
            Task::Fit | Task::Pair => 1 + self.seed % 3,
            Task::Route => {
                if self.seed.is_multiple_of(2) {
                    8
                } else {
                    2
                }
            }
            Task::Balance => 4 + self.seed % 5,
            Task::Play => 5,
            _ => 0,
        }
    }

    /// The original remains on line zero. Preview the discrepancy on
    /// each line while sliding the other document before filing it.
    pub fn ledger(&self) -> [i16; 4] {
        let amount = i16::from(self.seed % 8) + 2;
        let mut values = [0; 4];
        values[self.goal(Task::Pair) as usize] -= amount;
        values[self.cursor as usize] += amount;
        values
    }

    pub fn barrier(&self) -> u8 {
        if self.seed.is_multiple_of(4) { 3 } else { 1 }
    }

    pub(super) fn move_piece(&mut self, task: Task, input: Stroke) -> Result<bool, CareerError> {
        use Stroke::*;
        let goal = self.goal(task);
        let old = self.cursor;
        let invalid = || CareerError::WrongTool;
        match task {
            Task::Response => return Err(invalid()),
            Task::Take | Task::Meet | Task::Hand => {
                return (input == Use).then_some(true).ok_or_else(invalid);
            }
            Task::Play => {
                if input == Use {
                    return Err(invalid());
                }
                if input != self.phrase()[old as usize] {
                    self.cursor = 0;
                    self.errors = self.errors.saturating_add(1);
                    return Ok(false);
                }
                self.cursor += 1;
            }
            Task::Pair => {
                match input {
                    Left => self.cursor = old.saturating_sub(1),
                    Right => self.cursor = (old + 1).min(3),
                    Up if self.ledger() == [0; 4] => return Ok(true),
                    Up => self.errors = self.errors.saturating_add(1),
                    _ => return Err(invalid()),
                }
                return Ok(false);
            }
            Task::Fit => {
                self.cursor = match input {
                    Left => (old + 3) % 4,
                    Right => (old + 1) % 4,
                    Up if old == goal => return Ok(true),
                    Up => {
                        self.errors = self.errors.saturating_add(1);
                        old
                    }
                    _ => return Err(invalid()),
                };
                return Ok(false);
            }
            Task::Balance => {
                let delta = match input {
                    Left => -1,
                    Right => 1,
                    Up => 3,
                    Down => -3,
                    Use | Utility => return Err(invalid()),
                };
                let value = old as i16 + delta;
                if !(0..=9).contains(&value) {
                    self.errors = self.errors.saturating_add(1);
                }
                self.cursor = value.clamp(0, 9) as u8;
            }
            Task::Route => {
                let next = match input {
                    Left if !old.is_multiple_of(3) => old - 1,
                    Right if old % 3 != 2 => old + 1,
                    Up if old >= 3 => old - 3,
                    Down if old < 6 => old + 3,
                    Use | Utility => return Err(invalid()),
                    _ => old,
                };
                if next == self.barrier() || next == old {
                    self.errors = self.errors.saturating_add(1);
                    return Ok(false);
                }
                self.cursor = next;
            }
        }
        Ok(self.cursor == goal)
    }
}

impl Assignment {
    pub fn route<'a>(&self, data: &'a GameData) -> &'a [String] {
        let profile = self.role.profile(data);
        if self.field.dispatch
            && let Some((_, route)) = &profile.dispatch
        {
            return route;
        }
        &profile.route
    }

    pub fn station<'a>(&self, data: &'a GameData) -> Option<&'a Site> {
        if self.done >= self.required {
            return None;
        }
        data.site(self.destination(data))
            .filter(|s| s.task != Task::Response)
    }

    pub(crate) fn operate(
        &mut self,
        data: &GameData,
        step: u8,
        input: Stroke,
        kit: &Toolkit,
        extra: u8,
    ) -> Result<(), CareerError> {
        let site = self.station(data).ok_or(CareerError::WrongTool)?;
        if self.done != step {
            return Err(CareerError::WrongTool);
        }
        let complete = if input == Stroke::Utility {
            self.field.utility_input(step, site.task)?
        } else {
            self.field.assisted_move(site.task, input)?
        };
        if complete {
            self.field.preparation |= site.task.manual();
            self.done += 1;
            self.inspected |= site.task.manual();
            self.field.cursor = 0;
            self.field.seed = self.field.seed.wrapping_add(37);
            let next = self.station(data).map(|s| s.task);
            self.field.next_station(site.task, next);
            if self.done == self.required {
                let allowance: u8 = kit
                    .equipped
                    .iter()
                    .filter(|skill| skill.compatible(data, self.role))
                    .map(|skill| {
                        let bonus = if skill.effect(data) == Effect::Finish {
                            2
                        } else {
                            1
                        };
                        bonus + u8::from(kit.upgraded.contains(skill))
                    })
                    .sum();
                let buffer = match self.kit {
                    super::Kit::Compact => 0,
                    super::Kit::Loan => 1,
                    super::Kit::Master => 2,
                };
                self.quality =
                    self.field.errors <= allowance.saturating_add(buffer).saturating_add(extra);
            }
        }
        Ok(())
    }
}
