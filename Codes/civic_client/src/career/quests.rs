use super::{controls::*, layout::*, workspace};
use bevy::prelude::*;
use civic_game::{Assignment, Outcome, Profession, Story};
use civic_ui::{self as ui, GameplayIcon as Icon};

/// The same personal case and settlement terms appear at acceptance and during work.
pub(super) fn brief(v: &View, p: &mut ChildSpawnerCommands, role: Profession) {
    let log = &v.career.quests;
    v.note(
        p,
        format!(
            "Personal request   /   {}",
            v.data.contact(&role.profile(v.data).contact).unwrap().name
        ),
    );
    for story in log.advances(v.data, role) {
        let step = log.handoffs(story).len() + 1;
        let brief = story.brief(v.data);
        v.accent(
            p,
            format!("{}   •   Step {step} of {}", brief.title, brief.steps.len()),
        );
        if role != brief.steps[step - 1] {
            v.note(p, "The venue will book the house act for this route.");
        }
    }
    let bonus = log.bonus(v.data, role);
    if bonus > 0 {
        v.note(
            p,
            format!("Full includes {bonus} credits for finishing the quest."),
        );
    }
    if let Some(record) = log.record(role) {
        match record.outcome {
            Outcome::Partial => v.note(
                p,
                "Follow-up requested. Finish the full brief to deliver the handoff.",
            ),
            Outcome::Deferred => v.note(
                p,
                "Rescheduled. The requester is still waiting for a delivery.",
            ),
            Outcome::Full => {}
        }
    }
}

pub(super) fn journal(v: &View, parent: &mut ChildSpawnerCommands) {
    let c = v.career;
    v.panel(parent, 49., |p| {
        if let Some(job) = &c.job {
            v.heading(p, Icon::Objective, "In progress");
            v.body(p, title(v, job.role));
            v.accent(p, format!("{} / {} matched   •   {} turns left",
                job.done, Assignment::required(v.data, job.role), job.turns));
            let key = job.destination(v.data);
            v.accent(p, format!("Next stop   /   {}", v.data.name(key).unwrap()));
            if let Some(site) = v.data.site(key) { v.body(p, &site.instruction); } else { v.body(p, "Return to the requester to hand in your work."); }
            v.button(p, "Return to market", Control::Close, true);
        } else if let Some(report) = &c.report {
            workspace::results(v, p, report);
        } else {
            v.heading(p, Icon::Journal, "Welcome day");
            v.body(p, "The learning hub mentor needs help welcoming visitors. Speak with the marked mentor in the market and take the Student placement.");
            v.note(p, "Match both requests for a Full result. The mentor will sign your Learning Portfolio.");
        }
        let mut heading = false;
        for &role in Profession::ALL {
            let Some(record) = c.quests.record(role) else { continue };
            if !heading {
                v.heading(p, Icon::Journal, "Work history");
                heading = true;
            }
            p.spawn(ui::panel(v.assets)).with_children(|entry| {
                v.accent(entry, if c.unlocked(role) {role.profile(v.data).name.as_str()} else {role.profile(v.data).placement.as_str()});
                v.note(entry, format!("{} delivered   •   Last result   {:?}{}", record.delivered,
                    record.outcome, if record.expired {"   •   Time expired"} else {""}));
                if record.delivered > 0 {
                    v.body(entry, role.profile(v.data).output.as_str());
                }
                if record.outcome != Outcome::Full && !c.job.as_ref().is_some_and(|j| j.role == role) {
                    v.note(entry, "Follow up with the requester.");
                }
            });
        }
    });
    v.panel(parent, 51., |p| {
        v.heading(p, Icon::Map, "Personal quests");
        let mut stories: Vec<_> = Story::ALL.into_iter().filter(|&story| {
            !c.quests.handoffs(story).is_empty() ||
                c.job.as_ref().is_some_and(|j| story.brief(v.data).steps[0] == j.role)
        }).collect();
        if stories.is_empty() {
            v.body(p, "First steps at Alder Market");
            v.accent(p, if c.delivered(Profession::Student) > 0 {"Learning Portfolio earned"} else {"Earn a Learning Portfolio"});
            v.note(p, "After Welcome day, complete a new placement to begin a personal quest. Each request leads to work in another profession.");
        } else {
            v.note(p, "Track a quest to highlight its next available assignment in the market.");
        }
        stories.sort_by_key(|&s| (v.desk.tracked_story(v.data) != Some(s), c.quests.next(v.data, s).next().is_none()));
        for story in stories {
            p.spawn(ui::panel(v.assets)).with_children(|card| story_card(v, card, story));
        }
    });
}

fn title<'a>(v: &'a View, role: Profession) -> &'a str {
    if v.career.delivered(role) == 0 {
        role.profile(v.data).placement.as_str()
    } else {
        role.profile(v.data).job.as_str()
    }
}

fn story_card(v: &View, p: &mut ChildSpawnerCommands, story: Story) {
    let brief = story.brief(v.data);
    let log = &v.career.quests;
    let done = log.handoffs(story);
    let total = brief.steps.len();
    v.accent(p, format!("{}    {}/{total}", brief.title, done.len()));
    v.note(p, brief.requester.as_str());
    v.body(p, brief.goal.as_str());
    p.spawn(ui::progress(v.assets, done.len() as f32 / total as f32));
    for (index, &role) in done.iter().enumerate() {
        let output = if role == brief.steps[index] {
            role.profile(v.data).output.as_str()
        } else {
            "Event Plan with house act"
        };
        v.accent(p, format!("{}.   {output}", index + 1));
    }
    if done.len() == total {
        v.body(p, brief.conclusion.as_str());
        v.accent(
            p,
            format!("Complete   •   {} credits paid", v.data.market.story_bonus),
        );
        return;
    }
    for role in log.next(v.data, story) {
        if v.career.job.as_ref().is_some_and(|j| j.role == role) {
            v.accent(p, format!("In progress   /   {}", title(v, role)));
            break;
        }
        if v.career.eligible(v.data, role).is_err() {
            v.body(
                p,
                format!(
                    "Earn {} more career XP to open the next assignment.",
                    role.threshold(v.data).saturating_sub(v.career.xp)
                ),
            );
            break;
        }
        let prefix = if brief.alternate_middle == Some(role) {
            "Or book the house act"
        } else {
            "Next request"
        };
        v.body(
            p,
            format!(
                "{prefix}   /   {}   •   {}",
                v.data.name(&role.profile(v.data).contact).unwrap(),
                title(v, role)
            ),
        );
    }
    v.note(
        p,
        format!(
            "Complete all steps with Full results for {} bonus credits.",
            v.data.market.story_bonus
        ),
    );
    let tracked = v.desk.tracked_story(v.data) == Some(story);
    v.button(
        p,
        if tracked {
            "Stop tracking"
        } else {
            "Track quest"
        },
        Control::Track(story),
        !tracked,
    );
}
