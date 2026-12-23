use super::{controls::*, layout::*};
use bevy::prelude::*;
use civic_game::{Assignment, CareerAction, Move, Outcome, Profession, Rank, Report, Skill};
use civic_ui::{self as ui, GameplayIcon as Icon};

fn action(
    v: &View,
    p: &mut ChildSpawnerCommands,
    job: &Assignment,
    choice: Move,
    title: &str,
    primary: bool,
) {
    match job.cost(v.data, choice, &v.career.toolkit) {
        Ok(cost) => {
            let label = if choice == Move::Close {
                title.into()
            } else if cost == 0 {
                format!("{title}   /   Free")
            } else {
                format!(
                    "{title}   /   {cost} {}",
                    if cost == 1 { "turn" } else { "turns" }
                )
            };
            v.button(
                p,
                label,
                Control::Submit(CareerAction::Work(choice)),
                primary,
            );
        }
        Err(reason) => v.note(p, format!("{title}   •   {}", reason.reason())),
    }
}

pub(super) fn work(v: &View, parent: &mut ChildSpawnerCommands, job: &Assignment) {
    let profile = job.role.profile(v.data);
    let required = Assignment::required(v.data, job.role);
    let outcome = job.outcome();
    v.panel(parent, 1., |p| {
        let key = v.desk.location.as_deref().unwrap();

        if let Some(site) = v.data.site(key) {v.note(p, &site.instruction);}
        v.heading(
            p,
            if v.career.unlocked(job.role) {icon(job.role)} else { Icon::Offer },
            format!("{}    •    {} {} left", if v.career.unlocked(job.role) {profile.name.as_str()} else {"Placement"}, job.turns, if job.turns == 1 { "turn" } else { "turns" }),
        );
        v.body(
            p,
            if v.career.delivered(job.role) == 0 {
                profile.placement.as_str()
            } else {
                profile.job.as_str()
            },
        );
        v.accent(
            p,
            format!(
                "{} / {required} matched    •    {} for Partial",
                job.done,
                required.div_ceil(2)
            ),
        );
        p.spawn(ui::progress(
            v.assets,
            f32::from(job.done) / f32::from(required),
        ));
        p.spawn(ui::panel(v.assets)).with_children(|card| {
            if key == profile.contact {
                v.accent(card, "Report to the requester");
                v.body(card, if outcome == Outcome::Full {"All objectives met. Hand in your work to collect your rewards."} else {"You can turn in the current result or return to the market to continue working."});
            } else if let Some(cue) = job.cue {
                v.accent(
                    card,
                    if job.missed {
                        "Mismatch. Try another response."
                    } else if job.grouped {
                        "Grouped   /   Match to reveal the next cue"
                    } else if job.paired() {
                        "Two compatible requests"
                    } else {
                        "Choose a response"
                    },
                );
                v.body(card, profile.decisions[cue as usize].0.as_str());
                for (i, (_, title)) in profile.decisions.iter().enumerate() {
                    action(v, card, job, Move::Respond(i as u8), title, false);
                }
                v.note(
                    card,
                    "A match advances the job. A miss spends the turns and keeps this cue.",
                );
            } else {
                v.accent(card, "Matched! A new cue is hidden.");
                v.body(
                    card,
                    format!(
                        "Inspect to reveal the next cue for {}.",
                        profile.target.label()
                    ),
                );
                action(v, card, job, Move::Inspect, profile.inspect.as_str(), true);
                if !job.inspected && outcome == Outcome::Deferred && v.career.learning_available(job.role) {
                        v.note(
                            card,
                            "First inspection earns 5 XP even if this job ends Deferred.",
                        );
                }
                if job.turns >= 3 {
                    v.accent(card, profile.target.shortcut());
                    v.note(card, "Skip inspection and predict the change. A match saves 1 turn. A miss reveals the cue and costs 3 turns.");
                    for (i, (_, title)) in profile.decisions.iter().enumerate() {
                        if job.previous != Some(i as u8) {
                            action(v, card, job, Move::Anticipate(i as u8), title, false);
                        }
                    }
                }
            }
        });

        v.heading(p, Icon::Reward, format!("{outcome:?} if handed in now"));
        let reward = v.career.preview(v.data, job, outcome);
        super::quests::brief(v, p, job.role);
        v.body(
            p,
            format!(
                "+{} XP   /   {} credits   /   +{} practice",
                reward.xp, reward.credits, reward.practice
            ),
        );
        if v.desk.location.as_deref() == Some(&profile.contact) {
            action(
                v,
                p,
                job,
                Move::Close,
                &format!("Hand in   •   {outcome:?}"),
                true,
            );
            if outcome != Outcome::Full {
                return;
            }
        } else {
            v.note(
                p,
                format!(
                    "Return to {} to hand in your work.",
                    v.data.name(&profile.contact).unwrap()
                ),
            );
        }
        v.note(
            p,
            "The deadline settles the earned result. Only Full unlocks a placement.",
        );
        v.accent(p, format!("{}   /   {}", job.kit.label(), profile.kit));
        if job.quality {
            v.accent(p, "Quality prepared. Finish Full to earn the bonus.");
        } else {
            v.note(
                p,
                "Polish before hand-in for +10 XP, +20 credits and +5 practice on Full.",
            );
            action(v, p, job, Move::Polish, "Polish", false);
        }
        v.button(p, "Quest journal", Control::Page(Page::Journal), false);
        v.heading(p, Icon::Effect, "Equipped skills");
        if v.career.toolkit.equipped.is_empty() {
            v.note(
                p,
                "Earn practice to learn skills, then equip them before your next job.",
            );
        }
        for &skill in &v.career.toolkit.equipped {
            v.note(p, skill.effect(v.data).description());
            if skill.compatible(v.data, job.role) {
                action(v, p, job, Move::Use(skill), skill.name(v.data), true);
            } else {
                v.note(
                    p,
                    format!(
                        "{} needs {}.",
                        skill.name(v.data),
                        skill.source.profile(v.data).target.label()
                    ),
                );
            }
        }
    });
}

pub(super) fn results(v: &View, parent: &mut ChildSpawnerCommands, report: &Report) {
    let role = report.role;
    let profile = role.profile(v.data);
    let full = report.outcome == Outcome::Full;
    parent.spawn(ui::panel(v.assets)).with_children(|p| {
        v.heading(
            p,
            if v.career.unlocked(role) {
                icon(role)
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
        if report.expired {
            v.note(p, "Time expired. Your completed work counts.");
        }
        if full {
            v.accent(p, format!("Delivered   •   {}", profile.output.as_str()));
            if report.placement {
                v.body(
                    p,
                    if role == Profession::Student {
                        "Welcome day complete! Choose your first profession."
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
        if v.career.rank(role) == Rank::Master && v.career.practice(role) - report.practice < 60 {
            v.accent(p, "Master reached   /   Master kit unlocked");
        }
        for s in Skill::pair(role) {
            let points = v.career.practice(role);
            if v.career.learned(s) && points - report.practice < s.required() {
                v.accent(p, format!("New skill   /   {}", s.name(v.data)));
            }
        }
        v.note(p, "Talk to a resident for your next assignment.");
        p.spawn(grid(2)).with_children(|r| {
            v.button(r, "Career path", Control::Page(Page::Paths), true);
            v.button(r, "Skills", Control::Page(Page::Skills), false);
        });
    });
}
