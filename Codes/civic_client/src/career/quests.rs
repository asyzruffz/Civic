use super::{briefing::results, desk::Control, view::View};
use bevy::prelude::*;
use civic_game::{Assignment, CareerAction, Outcome, Profession, Story};
use civic_ui::{self as ui, GameplayIcon as Icon};

pub(super) fn journal(v: &View, parent: &mut ChildSpawnerCommands) {
    let c = v.career;
    v.panel(parent, 49., |p| {
        if let Some(job) = &c.job {
            v.heading(p, Icon::Objective, "In progress");
            if job.field.dispatch {
                v.body(
                    p,
                    format!(
                        "Delivery from {}",
                        v.data.name(&job.route(v.data)[0]).unwrap()
                    ),
                );
            } else {
                v.body(p, title(v, job.role));
            }
            if v.data.uses_stations(job.role) {
                v.accent(
                    p,
                    format!(
                        "{}   •   {} / {} complete",
                        if job.field.routine {
                            "Personal practice"
                        } else {
                            "Assignment"
                        },
                        job.done,
                        job.required
                    ),
                );
                if let Some(item) = c.cargo() {
                    v.body(
                        p,
                        format!(
                            "{} #{}   •   {:?}   •   {} spaces",
                            item.kind.name(v.data),
                            item.id,
                            item.location,
                            item.spaces(v.data)
                        ),
                    );
                    v.note(
                        p,
                        format!(
                            "From {} to {}",
                            v.data.name(&item.source).unwrap_or("station"),
                            v.data.name(&item.destination).unwrap_or("recipient")
                        ),
                    );
                }
                if let Some(tool) = job.field.tool {
                    v.note(
                        p,
                        format!(
                            "{}   •   {}",
                            job.role.profile(v.data).utility,
                            tool.description()
                        ),
                    );
                }
                v.button(p, "Inventory", Control::Page(super::desk::Page::Bag), false);
                v.note(
                    p,
                    format!(
                        "Earned so far   •   {} XP   /   {} practice",
                        job.field.paid_xp, job.field.paid_practice
                    ),
                );
                if job.field.dispatch {
                    v.note(
                        p,
                        format!(
                            "{} in your custody   •   {} at the rack",
                            c.dispatch_load().count(),
                            c.waiting(job.role)
                        ),
                    );
                }
                if job.field.routine {
                    v.button(
                        p,
                        if job.field.dispatch {
                            "Return outstanding orders"
                        } else {
                            "Release personal case"
                        },
                        Control::Submit(CareerAction::Release),
                        false,
                    );
                }
            } else {
                v.accent(
                    p,
                    format!(
                        "{} / {} matched   •   {} turns left",
                        job.done,
                        Assignment::required(v.data, job.role),
                        job.turns
                    ),
                );
            }
            let key = c.work_target(v.data).unwrap();
            v.accent(p, format!("Next stop   /   {}", v.data.name(key).unwrap()));
            if let Some(site) = v.data.site(key).filter(|_| job.done < job.required) {
                if let Some(item) = c.inventory.slot(civic_game::Location::Tray) {
                    v.body(
                        p,
                        format!(
                            "Collect {} from the tray before continuing.",
                            item.kind.name(v.data)
                        ),
                    );
                } else {
                    v.body(p, &site.instruction);
                }
            } else {
                v.body(p, "Return to the requester to hand in your work.");
            }
            v.button(p, "Return to work", Control::Close, true);
            for key in &job.route(v.data)[..job.done as usize] {
                if let Some(site) = v.data.site(key).filter(|s| !s.result.is_empty()) {
                    v.note(p, &site.result);
                }
            }
        } else if let Some(report) = &c.report {
            results(v, p, report);
        } else {
            let first = v.data.rules.starter.profile(v.data);
            v.heading(p, Icon::Journal, &first.placement);
            v.body(
                p,
                format!(
                    "Speak with {} to take the {} placement.",
                    v.data.name(&first.contact).unwrap(),
                    first.name
                ),
            );
            v.note(
                p,
                format!("Finish the assignment to earn {}.", first.output),
            );
        }
        let mut heading = false;
        for role in v.data.professions() {
            let Some(record) = c.quests.record(role) else {
                continue;
            };
            if !heading {
                v.heading(p, Icon::Journal, "Work history");
                heading = true;
            }
            p.spawn(ui::panel(v.assets)).with_children(|entry| {
                v.accent(
                    entry,
                    if c.unlocked(role) {
                        role.profile(v.data).name.as_str()
                    } else {
                        role.profile(v.data).placement.as_str()
                    },
                );
                v.note(
                    entry,
                    format!(
                        "{} delivered   •   Last result   {:?}{}",
                        record.delivered,
                        record.outcome,
                        if record.expired {
                            "   •   Time expired"
                        } else {
                            ""
                        }
                    ),
                );
                if record.delivered > 0 {
                    v.body(entry, role.profile(v.data).output.as_str());
                }
                if record.outcome != Outcome::Full
                    && !c.job.as_ref().is_some_and(|j| j.role == role)
                {
                    v.note(entry, "Follow up with the requester.");
                }
            });
        }
    });
    v.panel(parent, 51., |p| {
        v.heading(p, Icon::Map, "Personal quests");
        let mut stories: Vec<_> = v
            .data
            .stories()
            .filter(|&story| {
                !c.quests.handoffs(story).is_empty()
                    || c.job
                        .as_ref()
                        .is_some_and(|j| story.brief(v.data).choices(0).any(|r| r == j.role))
            })
            .collect();
        if stories.is_empty() {
            let starter = v.data.rules.starter;
            let output = &starter.profile(v.data).output;
            if c.delivered(starter) > 0 {
                v.accent(p, format!("{output} earned"));
            } else {
                v.accent(p, format!("Earn {output}"));
            }
            if v.data.stories().len() > 0 {
                v.note(p, "Complete placements to begin personal quests.");
            }
        } else {
            v.note(
                p,
                "Track a quest to highlight its next available assignment.",
            );
        }
        stories.sort_by_key(|&s| {
            (
                v.desk.tracked_story(v.data) != Some(s),
                c.quests.next(v.data, s).next().is_none(),
            )
        });
        for story in stories {
            p.spawn(ui::panel(v.assets))
                .with_children(|card| story_card(v, card, story));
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
        let output = &role.profile(v.data).output;
        v.accent(p, format!("{}.   {output}", index + 1));
    }
    if done.len() == total {
        v.body(p, brief.conclusion.as_str());
        v.accent(
            p,
            format!("Complete   •   {} credits paid", v.data.rules.story_bonus),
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
        let prefix = if brief.alternatives.get(&done.len()) == Some(&role) {
            "Alternative"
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
            v.data.rules.story_bonus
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
