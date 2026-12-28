//! Context for the visible station controls, derived from the confirmed assignment.
use super::field::KEYS;
use crate::input::{Action, KeyBindings};
use civic_game::{Assignment, GameData, Task, Utility};

pub(super) fn scan(career: &civic_game::Career, data: &GameData) -> Option<String> {
    use civic_game::{Kind, Location};
    let role = career.active;
    if role.profile(data).effect != Some(Utility::Scanner)
        || career.inventory.slot(Location::Utility)?.kind != Kind::Utility(role)
    {
        return None;
    }
    let item = career
        .inventory
        .items()
        .filter(|i| i.location == Location::Rack(role))
        .min_by_key(|i| i.id)?;
    let destination = data.site(&item.destination)?;
    let compatible = item.kind.definition(data)?.key == destination.needs;
    let free = career.inventory.space(data, Location::Bag).free();
    let count = u32::from(free / item.spaces(data)).min(career.waiting(role));
    let fit = if compatible {
        "matches"
    } else {
        "incompatible with"
    };
    Some(format!(
        "Label scanner   •   #{} {fit} {}   •   Room for {count} waiting",
        item.id, destination.name
    ))
}

pub(super) fn hint(job: &Assignment, data: &GameData, keys: &KeyBindings) -> Option<String> {
    use Utility::*;
    let f = &job.field;
    let task = job.station(data)?.task;
    let tool = f.tool?;
    let profile = job.role.profile(data);
    let name = &profile.utility;
    let key = keys.label(Action::Continue);
    let goal = f.goal(task);
    let saved = f.assist.saved;
    let cur = f.cursor;
    let active = f.assist.active;
    let linked = f.assist.linked;
    let path = || {
        f.trail()
            .iter()
            .map(|n| (n + 1).to_string())
            .collect::<Vec<_>>()
            .join(" → ")
    };
    let side = |i: u8| ["north", "east", "south", "west"][i as usize];
    let detail = match (tool,task) {
        (Adapter,Task::Take) => return Some(format!("{name}   •   Also prints at {}", data.name(&profile.backup)?)),
        (Recorder,Task::Route) if linked => "Witness on tape   “The hall changed to Canalside.”   Replay to follow the signed entry.".into(),
        (Companion,Task::Fit) if linked => return Some(format!("{name}   •   Both visitors tagged for Birch Clinic. Confirm the channel.")),
        (Loop,Task::Play) if linked => return Some(format!("{name}   •   House motif playing under the new refrain.")),
        (Duplicate,Task::Balance) if linked => return Some(format!("{name}   •   Linked receipt copied {} into the till.",goal/2)),
        (Stamp,Task::Route) if linked => return Some(format!("{name}   •   Request #{} held at the open drawer.",f.cargo?)),
        (Viewer, Task::Play) if linked => return Some(format!("{name}   •   First edit cued from the preview.")),
        (Release,Task::Fit) if linked => return Some(format!("{name}   •   Reuse recovered fitting here. No second fastener needed.")),
        (Pennant,Task::Fit) if linked => "Signal the steward to align the divider.".into(),
        _ if f.utility_at(job.done, task).is_none() => return None,
        (Scoop,_) => format!("{} portions left in batch   •   {} still needed   •   Scoop up to two",9-cur,goal.saturating_sub(cur)),
        (Checklist,_) if active => format!("Missing microphone   •   Follow {}",path()),
        (Cue,_) if active => format!("Entrance {} marked   •   Clip a new entrance",saved?+1),
        (Loop,_) if active => "Loop armed   •   Play the house motif to record it".into(),
        (Cord,_) => format!("Clear aisle {}   •   Slide to corner",path()),
        (Gauge,_) if active => format!("Cart width 1 tile   •   Stops before contact   •   Clear path {}",path()),
        (Lens,_) if active => format!("Clue {}   /   outline {}   •   Match the next edge",cur+1,goal+1),
        (Clock,_) if active => format!("{} stops to bay   •   Departure in {} beats   •   Express along clear lane", f.trail().len()-1,2+f.seed%3),
        (Pennant,_) if active => "Steward marked   •   Finish the route to send the signal".into(),
        (Overlay,_) if active => format!("Return stops {}   •   Advance one stop",f.trail().iter().rev().map(|n|(n+1).to_string()).collect::<Vec<_>>().join(" → ")),
        (Proposal,_) if active => format!("Held slot {}   •   Trial slot {}   •   Swap",saved?+1,cur+1),
        (Clips,_) if active => format!("Display {} credits   •   Trial {} credits   •   Swap clips",saved?,cur),
        (Dial,_) => format!("Day {cur}   /   Evening {goal}   •   Transfer half the difference"),
        (Angle,_) if active => format!("Visitor view from {}   •   Confirm the trial angle",side(cur)),
        (Sightline,_) if active => format!("{} approach sees the sign   •   {} group needs it",side(cur),side(goal)),
        (Scanner,_) if active => format!("Label #{} fits {}   •   Confirm insertion",f.cargo?,job.station(data)?.name),
        (Viewer,_) if active => {
            let mut next = f.clone();
            next.seed = next.seed.wrapping_add(37);
            let beats = next.phrase().map(|s| keys.label(KEYS.iter().find(|(_,k)| *k == s).unwrap().0));
            format!("Preview   {}   •   Take marked reel", beats.join("  "))
        }
        (Release,_) if active => "Clip armed   •   Fit the lens to recover its fastener".into(),
        _ => tool.description().into(),
    };
    Some(format!("[{key}] {name}   •   {detail}"))
}
