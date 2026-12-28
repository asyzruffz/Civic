use super::{
    briefing::brief,
    desk::{Control, Page},
    view::View,
};
use bevy::prelude::*;
use civic_game::{Assignment, CareerAction, Move, Outcome};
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
    v.panel(parent, 1., |p| {
        let Some(key) = v.desk.location.as_deref() else {
            return;
        };
        objective(v, p, job, key);
        p.spawn(ui::panel(v.assets))
            .with_children(|card| decisions(v, card, job, key));
        rewards(v, p, job);
    });
}

fn objective(v: &View, p: &mut ChildSpawnerCommands, job: &Assignment, key: &str) {
    let profile = job.role.profile(v.data);
    let required = job.required;
    if let Some(site) = v.data.site(key).filter(|_| job.done < job.required) {
        v.note(p, &site.instruction);
    }
    if v.data.uses_stations(job.role) {
        v.heading(p, v.icon(job.role), &profile.name);
    } else {
        v.heading(
            p,
            if v.career.unlocked(job.role) {
                v.icon(job.role)
            } else {
                Icon::Offer
            },
            format!(
                "{}    •    {} {} left",
                if v.career.unlocked(job.role) {
                    profile.name.as_str()
                } else {
                    "Placement"
                },
                job.turns,
                if job.turns == 1 { "turn" } else { "turns" }
            ),
        );
    }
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
            "{} / {required} complete    •    {} for Partial",
            job.done,
            required.div_ceil(2)
        ),
    );
    p.spawn(ui::progress(
        v.assets,
        f32::from(job.done) / f32::from(required),
    ));
}

fn decisions(v: &View, card: &mut ChildSpawnerCommands, job: &Assignment, key: &str) {
    let profile = job.role.profile(v.data);
    let outcome = job.outcome();
    if key == profile.contact {
        v.accent(card, "Report to the requester");
        v.body(
            card,
            if outcome == Outcome::Full {
                "All objectives met. Hand in your work to collect your rewards."
            } else {
                "You can turn in the current result or return to work to continue working."
            },
        );
    } else if let Some(cue) = job.cue {
        v.accent(
            card,
            if job.missed {
                "Mismatch. Try another response."
            } else if job.grouped {
                "Grouped   /   Match to reveal the next cue"
            } else if job.paired(v.data) {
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
                profile.target.definition(v.data).label.as_str()
            ),
        );
        action(v, card, job, Move::Inspect, profile.inspect.as_str(), true);
        if !job.inspected && outcome == Outcome::Deferred && v.career.learning_available(job.role) {
            v.note(
                card,
                format!(
                    "First inspection earns {} XP even if this job ends Deferred.",
                    v.data.rules.balance.learning_xp
                ),
            );
        }
        if job.turns >= 3 {
            v.accent(card, profile.target.definition(v.data).shortcut.as_str());
            v.note(card, "Skip inspection and predict the change. A match saves 1 turn. A miss reveals the cue and costs 3 turns.");
            for (i, (_, title)) in profile.decisions.iter().enumerate() {
                if job.previous != Some(i as u8) {
                    action(v, card, job, Move::Anticipate(i as u8), title, false);
                }
            }
        }
    }
}

fn rewards(v: &View, p: &mut ChildSpawnerCommands, job: &Assignment) {
    let profile = job.role.profile(v.data);
    let outcome = job.outcome();
    v.heading(p, Icon::Reward, format!("{outcome:?} if handed in now"));
    let reward = v.career.preview(v.data, job, outcome);
    brief(v, p, job.role);
    v.body(
        p,
        format!(
            "+{} XP   /   {} credits   /   +{} practice",
            reward.xp.saturating_sub(job.field.paid_xp),
            reward.credits,
            reward.practice.saturating_sub(job.field.paid_practice)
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
    if v.data.uses_stations(job.role) {
        v.note(
            p,
            format!(
                "{} mistakes   •   {}",
                job.field.errors,
                if job.quality {
                    "Quality earned"
                } else {
                    "Quality depends on accuracy"
                }
            ),
        );
        v.button(p, "Quest journal", Control::Page(Page::Journal), false);
        return;
    }
    if job.quality {
        v.accent(p, "Quality prepared. Finish Full to earn the bonus.");
    } else {
        let bonus = &v.data.rules.balance.quality;
        v.note(
            p,
            format!(
                "Polish before hand-in for +{} XP, +{} credits and +{} practice on Full.",
                bonus.xp, bonus.credits, bonus.practice
            ),
        );
        action(v, p, job, Move::Polish, "Polish", false);
    }
    v.button(p, "Quest journal", Control::Page(Page::Journal), false);
    equipped(v, p, job);
}

fn equipped(v: &View, p: &mut ChildSpawnerCommands, job: &Assignment) {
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
                    skill
                        .source
                        .profile(v.data)
                        .target
                        .definition(v.data)
                        .label
                        .as_str()
                ),
            );
        }
    }
}
