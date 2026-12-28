//! Equipment changes the controls of a particular physical step. The assignment
//! owns the effect so changing focus or closing the inventory cannot reset it.
use super::{FieldWork, Stroke, Task};
use crate::CareerError;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Utility {
    Checklist,
    Loop,
    Scoop,
    Companion,
    Adapter,
    Stamp,
    Scanner,
    Cue,
    Cord,
    Angle,
    Recorder,
    Pennant,
    Lens,
    Dial,
    Clock,
    Duplicate,
    Overlay,
    Light,
    Viewer,
    Clips,
    Sightline,
    Gauge,
    Release,
    Proposal,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UtilityState {
    pub active: bool,
    pub saved: Option<u8>,
    pub linked: bool,
}

impl Utility {
    pub fn description(self) -> &'static str {
        use Utility::*;
        match self {
            Checklist => {
                "Mark the missing mic on the sorting mat and follow the highlighted trail."
            }
            Loop => "Loop the house phrase. Its first two beats carry over to the stage piano.",
            Scoop => "Measure servings left at the kitchen scales and scoop up to two at a time.",
            Companion => {
                "Tag the visitor and companion together to preselect their clinic channel."
            }
            Adapter => "Print your test slip at the Bulletin press instead of the Test printer.",
            Stamp => {
                "Stamp the queue number at intake. The clerk holds your place at the first open drawer."
            }
            Scanner => {
                "Scan a parcel or lunch for its destination and line up the matching socket before fitting."
            }
            Cue => "Clip the current entrance. On a missed cue, resume there.",
            Cord => "Stretch the cord down the aisle to move the counter to the next clear corner.",
            Angle => {
                "Turn the trial sign to the visitor’s approach and see its direction before pressing fit."
            }
            Recorder => {
                "Record the witness with permission. Replay the statement at the archive to find the signed entry."
            }
            Pennant => {
                "Raise a pennant at the layout to mark the steward and signal the clear divider direction."
            }
            Lens => "Compare the case outline and clue side by side. Superimpose matching edges.",
            Dial => "Compare the two lighting loads. Transfer the difference in half steps.",
            Clock => {
                "Compare travel time to the next departure and take a direct connection across a clear row."
            }
            Duplicate => {
                "Stamp the copy onto the original sale line. Carry its subtotal to the accountant."
            }
            Overlay => "Trace an accessible return route. Follow it one stop per press.",
            Light => "Flash a visible beat for the front row. It echoes the current note.",
            Viewer => {
                "Preview the cut at the footage rack. The edit deck cues the first cut from that preview."
            }
            Clips => {
                "Clip the displayed weight. Swap between it and a new listing without printing again."
            }
            Sightline => {
                "Check which group sees the arrow. Block a blind placement before it costs a mistake."
            }
            Gauge => {
                "Test the cart width at the next tile. Stop before hitting an obstruction or edge."
            }
            Release => {
                "Unclip the trial fitting and reuse it at the lookout, keeping the final supply."
            }
            Proposal => "Save the choir’s proposed slot. Swap it with a second trial layout.",
        }
    }

    pub(crate) fn supports(self, step: u8, task: Task) -> bool {
        use Utility::*;
        match self {
            Adapter | Stamp | Viewer => task == Task::Take,
            Companion | Recorder => task == Task::Meet,
            Loop | Cue => task == Task::Play && step == 1,
            Light => task == Task::Play && step == 2,
            Scoop | Dial | Clips => task == Task::Balance,
            Scanner | Angle | Sightline => task == Task::Fit,
            Release => task == Task::Fit && step == 1,
            Duplicate => task == Task::Pair,
            Checklist | Cord | Pennant | Lens | Clock | Overlay | Gauge | Proposal => {
                task == Task::Route
            }
        }
    }
}

impl FieldWork {
    pub fn utility_at(&self, step: u8, task: Task) -> Option<Utility> {
        self.tool.filter(|tool| {
            tool.supports(step, task)
                || self.assist.linked
                    && matches!(
                        (tool, task),
                        (Utility::Recorder, Task::Route) | (Utility::Pennant, Task::Fit)
                    )
        })
    }

    /// The shortest traversable continuation on the station's three-by-three board.
    pub fn trail(&self) -> Vec<u8> {
        let mut queue = std::collections::VecDeque::from([vec![self.cursor]]);
        let mut seen = [false; 9];
        while let Some(path) = queue.pop_front() {
            let current = *path.last().unwrap();
            if current == self.goal(Task::Route) {
                return path;
            }
            if std::mem::replace(&mut seen[current as usize], true) {
                continue;
            }
            for next in 0..9u8 {
                if next != self.barrier()
                    && (current / 3).abs_diff(next / 3) + (current % 3).abs_diff(next % 3) == 1
                {
                    let mut p = path.clone();
                    p.push(next);
                    queue.push_back(p);
                }
            }
        }
        vec![self.cursor]
    }

    fn follow(&mut self, stride: usize) -> bool {
        let path = self.trail();
        let mut end = 1;
        while end < stride
            && end + 1 < path.len()
            && i16::from(path[end + 1]) - i16::from(path[end])
                == i16::from(path[1]) - i16::from(path[0])
        {
            end += 1;
        }
        self.cursor = path[end.min(path.len() - 1)];
        self.cursor == self.goal(Task::Route)
    }

    pub(super) fn utility_input(&mut self, step: u8, task: Task) -> Result<bool, CareerError> {
        use Utility::*;
        let tool = self.utility_at(step, task).ok_or(CareerError::WrongTool)?;
        let active = self.assist.active;
        self.assist.active = true;
        let target = self.goal(task);
        match tool {
            Adapter | Companion | Stamp => return Ok(true),
            Viewer if active => return Ok(true),
            Recorder if task == Task::Meet => return Ok(true),
            Scoop => {
                self.cursor = if self.cursor < target {
                    self.cursor.saturating_add(2).min(target)
                } else {
                    self.cursor.saturating_sub(2).max(target)
                };
                return Ok(self.cursor == target);
            }
            Scanner | Angle => self.cursor = target,
            Cue => self.assist.saved = Some(self.cursor),
            Cord => return Ok(self.follow(2)),
            Recorder => return Ok(self.follow(1)),
            Pennant if task == Task::Fit => self.cursor = target,
            Lens if active => return Ok(self.follow(1)),
            Dial => {
                let amount = self.cursor.abs_diff(target).div_ceil(2);
                self.cursor = if self.cursor < target {
                    self.cursor + amount
                } else {
                    self.cursor - amount
                };
                return Ok(self.cursor == target);
            }
            Clock if active => {
                let stops = self.trail().len() - 1;
                let departure = 2 + usize::from(self.seed % 3);
                return Ok(self.follow(if stops >= departure { 2 } else { 1 }));
            }
            Duplicate => self.cursor = target,
            Overlay if active => return Ok(self.follow(1)),
            Light => {
                self.cursor += 1;
                return Ok(self.cursor == target);
            }
            Clips | Proposal => {
                if let Some(saved) = self.assist.saved.replace(self.cursor) {
                    self.cursor = saved;
                }
            }
            Checklist | Loop | Pennant | Lens | Clock | Overlay | Viewer | Sightline | Gauge
            | Release => {}
        }
        Ok(false)
    }

    pub(super) fn next_station(&mut self, task: Task, next: Option<Task>) {
        use Utility::*;
        let was_active = self.assist.active;
        self.assist.active = false;
        self.assist.saved = None;
        if was_active {
            self.assist.linked = true;
        }
        self.cursor = match (self.tool, task, next) {
            (Some(Loop), Task::Play, Some(Task::Play)) if was_active => 2,
            (Some(Companion), Task::Meet, Some(Task::Fit)) if was_active => self.goal(Task::Fit),
            (Some(Stamp), Task::Take, Some(Task::Route)) if was_active => self.trail()[1],
            (Some(Duplicate), Task::Pair, Some(Task::Balance)) if was_active => {
                self.goal(Task::Balance) / 2
            }
            (Some(Viewer), Task::Take, Some(Task::Play)) if was_active => 1,
            _ => 0,
        };
    }

    pub(super) fn assisted_move(&mut self, task: Task, input: Stroke) -> Result<bool, CareerError> {
        use Utility::*;
        let previous = self.cursor;
        let errors = self.errors;
        let done = self.move_piece(task, input)?;
        if self.assist.active && self.errors > errors {
            match self.tool {
                Some(Cue) => self.cursor = self.assist.saved.unwrap_or(0),
                Some(Gauge | Sightline) => {
                    self.cursor = previous;
                    self.errors = errors;
                }
                _ => {}
            }
        }
        Ok(done)
    }
}
