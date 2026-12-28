//! Terms at acceptance and during work, plus the final settlement.
use super::{
    desk::{Control, Page},
    view::View,
};
use bevy::prelude::*;
use civic_game::{Outcome, Profession, Rank, Report, Skill};
use civic_ui::career::grid;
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
            v.note(p, "This assignment follows an alternate route.");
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

pub(super) fn results(v: &View, parent: &mut ChildSpawnerCommands, report: &Report) {
    let role = report.role;
    let profile = role.profile(v.data);
    let full = report.outcome == Outcome::Full;
    parent.spawn(ui::panel(v.assets)).with_children(|p| {
        v.heading(
            p,
            if v.career.unlocked(role) {
                v.icon(role)
            } else {
                Icon::Offer
            },
            format!(
                "{}   /   {:?}",
                if v.career.unlocked(role) {
                    profile.name.as_str()
                } else {
                    "Placement"
                },
                report.outcome
            ),
        );
        if let Some(key) = &report.last_site
            && let Some(site) = v.data.site(key).filter(|s| !s.result.is_empty())
        {
            v.body(p, &site.result);
        }
        if v.data.uses_stations(role) {
            v.note(
                p,
                format!(
                    "{}   •   {} from site   /   {} personal",
                    profile.supply, report.site_used, report.personal_used
                ),
            );
            if let Some(id) = report.accepted {
                v.note(p, format!("Item #{id} accepted"));
            }
            if report.returned_tool {
                v.note(p, format!("{} returned", profile.kit));
            }
        }
        if report.expired {
            v.note(p, "Time expired. Your completed work counts.");
        }
        if report.routine {
            v.accent(p, "Personal work completed");
        } else if full {
            v.accent(p, format!("Delivered   •   {}", profile.output.as_str()));
            if report.placement {
                v.body(
                    p,
                    if role == v.data.rules.starter {
                        "First placement complete!"
                    } else {
                        "Profession unlocked! You can switch back to it at any time."
                    },
                );
            }
        } else {
            v.body(
                p,
                if report.placement {
                    "Try the placement again for a Full result. Your XP carries over."
                } else {
                    "Speak with the requester to try again."
                },
            );
        }
        v.rewards(
            p,
            format!(
                "+{} XP    •    +{} credits\n+{} practice    •    +{} reputation",
                report.xp, report.credits, report.practice, report.reputation
            ),
        );
        if report.story_bonus > 0 {
            v.accent(
                p,
                format!(
                    "Quest complete   •   {} bonus credits included",
                    report.story_bonus
                ),
            );
        }
        if report.quality {
            v.accent(p, "Quality bonus included");
        }
        if v.career.rank(v.data, role) == Rank::Master
            && v.career.practice(role) - report.practice < v.data.rules.balance.master
        {
            v.accent(p, "Master reached   /   Master kit unlocked");
        }
        for s in Skill::pair(role) {
            let points = v.career.practice(role);
            if v.career.learned(v.data, s) && points - report.practice < s.required(v.data) {
                v.accent(p, format!("New skill   /   {}", s.name(v.data)));
            }
        }
        for role in v.data.professions() {
            let profile = role.profile(v.data);
            if let Some((_, route)) = &profile.dispatch
                && v.career.waiting(role) > 0
            {
                v.accent(
                    p,
                    format!(
                        "{}   •   {} waiting at {}",
                        profile.name,
                        v.career.waiting(role),
                        v.data.name(&route[0]).unwrap()
                    ),
                );
            }
        }
        v.note(
            p,
            "Visit your home station for practice or ask a resident for an assignment.",
        );
        p.spawn(grid(2)).with_children(|r| {
            v.button(r, "Career path", Control::Page(Page::Paths), true);
            v.button(r, "Skills", Control::Page(Page::Skills), false);
        });
    });
}
