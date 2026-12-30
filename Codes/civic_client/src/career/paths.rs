use super::{CareerView as View, selection, visits::tier_roles};
use crate::{
    panels::{Control, Page},
    quests,
};
use bevy::prelude::*;
use civic_game::{Profession, Rank};
use civic_ui::{
    self as ui, GameplayIcon as Icon,
    career::{CareerCard, card as career_card, grid},
};

pub(crate) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let tier = v.browse.selected.profile(v.data).stage;
    v.panel(parent, 57., |p| {
        tabs(v, p, tier);
        p.spawn(grid(if tier == 0 { 1 } else { 3 }))
            .with_children(|cards| {
                for role in tier_roles(v.data, tier) {
                    card(v, cards, role);
                }
            });
    });
    v.panel(parent, 43., |p| {
        if v.career.unlocked(v.browse.selected) {
            profession(v, p);
        } else {
            discovery(v, p);
        }
    });
}

fn tabs(v: &View, p: &mut ChildSpawnerCommands, tier: u8) {
    let count = v
        .data
        .professions()
        .filter(|&r| v.career.unlocked(r))
        .count();
    v.heading(p, v.icon(v.data.rules.starter), "Your career path");
    v.note(
        p,
        format!(
            "{}   /   {count} of {} professions unlocked",
            tier_name(tier).to_uppercase(),
            v.data.professions().len()
        ),
    );
    p.spawn(grid(if v.compact { 2 } else { 4 }))
        .with_children(|r| {
            for (index, _) in v.data.rules.thresholds.iter().enumerate() {
                let index = index as u8;
                if tier_roles(v.data, index).next().is_none() {
                    continue;
                }
                v.segment(
                    r,
                    tier_name(index),
                    index as usize,
                    tier == index,
                    selection::Choice::Tier(index),
                );
            }
        });
}

fn tier_name(stage: u8) -> String {
    if stage == 0 {
        "Foundation".into()
    } else {
        format!("Stage {stage}")
    }
}

fn discovery(v: &View, p: &mut ChildSpawnerCommands) {
    let role = v.browse.selected;
    let stage = role.profile(v.data).stage;
    let xp = role.threshold(v.data);
    v.heading(p, Icon::Journal, tier_name(stage));
    v.accent(p, "Undiscovered professions");
    v.body(p, "Supervised placement   •   Full result required");
    v.accent(p, format!("{} / {xp} career XP", v.career.xp));
    p.spawn(ui::progress(v.assets, v.career.xp as f32 / xp as f32));
    if tier_roles(v.data, stage).any(|r| v.career.eligible(v.data, r).is_ok()) {
        v.body(p, "Available mentors");
        for candidate in tier_roles(v.data, stage)
            .filter(|&r| !v.career.unlocked(r) && v.career.eligible(v.data, r).is_ok())
        {
            let mentor = v.data.name(&candidate.profile(v.data).contact).unwrap();
            v.button(
                p,
                format!("Find {mentor}"),
                quests::Choice::Guide(candidate),
                false,
            );
        }
    } else if stage == 1 {
        v.note(
            p,
            format!(
                "Prerequisite   /   {}",
                v.data.rules.starter.profile(v.data).placement
            ),
        );
    } else {
        v.note(
            p,
            format!(
                "Prerequisite   /   Connected Stage {} profession",
                stage - 1
            ),
        );
    }
}

fn card(v: &View, grid: &mut ChildSpawnerCommands, role: Profession) {
    let known = v.career.unlocked(role);
    let active = known && v.browse.selected == role;
    career_card(
        &v.ui,
        grid,
        active,
        known.then(|| CareerCard {
            label: role.profile(v.data).name.as_str(),
            icon: v.icon(role),
            current: role == v.career.active,
            action: selection::Choice::Select(role),
        }),
    );
}

fn links(v: &View, p: &mut ChildSpawnerCommands, role: Profession) {
    let known: Vec<_> = role
        .profile(v.data)
        .predecessors
        .iter()
        .copied()
        .chain(role.successors(v.data))
        .filter(|&r| v.career.unlocked(r))
        .collect();
    if !known.is_empty() {
        v.accent(p, "Connected professions");
        p.spawn(grid(2)).with_children(|r| {
            for other in known {
                v.button(
                    r,
                    other.profile(v.data).name.as_str(),
                    selection::Choice::Select(other),
                    false,
                );
            }
        });
    }
    if let Some(next) = role.successors(v.data).next() {
        let xp = next.threshold(v.data);
        v.accent(
            p,
            format!("Next tier   /   {} of {xp} career XP", v.career.xp),
        );
        p.spawn(ui::progress(v.assets, v.career.xp as f32 / xp as f32));
    }
}

fn profession(v: &View, p: &mut ChildSpawnerCommands) {
    let c = v.career;
    let role = v.browse.selected;
    let profile = role.profile(v.data);
    let current = role == c.active;
    v.heading(p, v.icon(role), profile.name.as_str());
    v.note(
        p,
        if current {
            "CURRENT PROFESSION"
        } else {
            "COMPLETED PLACEMENT"
        },
    );
    v.body(
        p,
        format!("{}   •   {}", profile.job.as_str(), profile.output.as_str()),
    );
    let points = c.practice(role);
    let rank = c.rank(v.data, role);
    p.spawn(ui::panel(v.assets)).with_children(|track| {
        v.accent(
            track,
            format!("{rank:?}    •    {} completed", c.delivered(role)),
        );
        if let Some(next) = rank.next(v.data) {
            track.spawn(ui::progress(v.assets, points as f32 / next as f32));
            let reward = match rank {
                Rank::Apprentice => "Skilled and your first skill",
                Rank::Skilled => "Expert and your second skill",
                Rank::Expert => "Master and the master kit",
                Rank::Master => unreachable!(),
            };
            v.body(track, format!("{points} / {next} practice for {reward}"));
        } else {
            v.body(
                track,
                format!("{points} practice   •   Master kit unlocked"),
            );
        }
    });
    if current && c.job.is_none() {
        v.button(p, "Review skills", Control::Page(Page::Skills), false);
    }
    if !current && c.job.is_some() {
        v.note(p, "Finish your assignment before switching professions.");
    }

    if role == v.data.rules.starter {
        if c.delivered(role) == 0 {
            v.accent(p, "First placement");
            v.body(p, profile.placement.as_str());
            v.note(
                p,
                format!(
                    "{}   •   Full reward   /   {}",
                    v.data.name(&profile.contact).unwrap(),
                    profile.output
                ),
            );
        } else {
            v.accent(p, format!("{} earned", profile.output));
        }
    } else {
        links(v, p, role);
    }
    if c.job.is_none() {
        v.button(
            p,
            format!("Find {}", v.data.name(&profile.contact).unwrap()),
            quests::Choice::Guide(role),
            true,
        );
    }
}
