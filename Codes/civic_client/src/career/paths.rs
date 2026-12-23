use super::{controls::*, layout::*};
use bevy::prelude::*;
use civic_game::{CareerAction, Profession, Rank};
use civic_ui::{self as ui, GameplayIcon as Icon};

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let tier = v.desk.selected.profile(v.data).stage;
    if tier == 0 {
        v.panel(parent, 1., |p| {
            tabs(v, p, tier);
            profession(v, p);
        });
        return;
    }
    v.panel(parent, 53., |p| {
        tabs(v, p, tier);
        p.spawn(grid(3)).with_children(|cards| {
            for role in tier_roles(v.data, tier) {
                card(v, cards, role);
            }
        });
    });
    v.panel(parent, 47., |p| {
        if v.career.unlocked(v.desk.selected) {
            profession(v, p);
        } else {
            discovery(v, p);
        }
    });
}

fn tabs(v: &View, p: &mut ChildSpawnerCommands, tier: u8) {
    let count = Profession::ALL
        .iter()
        .filter(|&&r| v.career.unlocked(r))
        .count();
    v.heading(
        p,
        Icon::Student,
        format!("Career paths    {count} / {}", Profession::ALL.len()),
    );
    p.spawn(grid(if v.compact && tier != 0 { 2 } else { 4 }))
        .with_children(|r| {
            for index in 0..=3 {
                v.button(r, tier_name(index), Control::Tier(index), tier == index);
            }
        });
}

fn tier_name(stage: u8) -> &'static str {
    ["Foundation", "Stage 1", "Stage 2", "Stage 3"][stage as usize]
}

fn discovery(v: &View, p: &mut ChildSpawnerCommands) {
    let role = v.desk.selected;
    let stage = role.profile(v.data).stage;
    let xp = role.threshold(v.data);
    v.heading(p, Icon::Journal, tier_name(stage));
    v.accent(p, "Undiscovered professions");
    v.body(
        p,
        "Complete a supervised placement with a Full result to reveal a profession here.",
    );
    v.accent(p, format!("{} / {xp} career XP", v.career.xp));
    p.spawn(ui::progress(v.assets, v.career.xp as f32 / xp as f32));
    if tier_roles(v.data, stage).any(|r| v.career.eligible(v.data, r).is_ok()) {
        v.body(p, "Residents have new placements to offer.");
    } else if stage == 1 {
        v.note(
            p,
            "Complete Welcome day and earn enough career XP to find placements in the market.",
        );
    } else {
        v.note(
            p,
            format!(
                "Earn enough career XP and unlock a connected profession in Stage {}.",
                stage - 1
            ),
        );
    }
}

fn card(v: &View, grid: &mut ChildSpawnerCommands, role: Profession) {
    let known = v.career.unlocked(role);
    let active = known && v.desk.selected == role;
    ui::career::card(
        &v.ui,
        grid,
        active,
        known.then(|| ui::career::CareerCard {
            label: role.profile(v.data).name.as_str(),
            icon: icon(role),
            current: role == v.career.active,
            action: Control::Select(role),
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
                    Control::Select(other),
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
    let role = v.desk.selected;
    let profile = role.profile(v.data);
    let current = role == c.active;
    v.accent(
        p,
        if current {
            "Current profession"
        } else {
            "Unlocked profession"
        },
    );
    v.heading(p, icon(role), profile.name.as_str());
    v.body(
        p,
        format!("{}   •   {}", profile.job.as_str(), profile.output.as_str()),
    );
    let points = c.practice(role);
    let rank = c.rank(role);
    p.spawn(ui::panel(v.assets)).with_children(|track| {
        v.accent(
            track,
            format!("{rank:?}    •    {} completed", c.delivered(role)),
        );
        if let Some(next) = rank.next() {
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
    if !current {
        if c.job.is_none() {
            v.button(
                p,
                format!("Switch to {}", profile.name.as_str()),
                Control::Submit(CareerAction::Switch(role)),
                true,
            );
        } else {
            v.note(p, "Finish your assignment before switching professions.");
        }
    }

    if role == Profession::Student {
        if c.delivered(role) == 0 {
            v.accent(p, "First placement");
            v.body(p, profile.placement.as_str());
            v.note(
                p,
                "Talk to the marked mentor and finish with a Full result to earn your Learning Portfolio.",
            );
        } else {
            v.accent(p, "Learning Portfolio earned");
            v.note(p, "Talk to residents to discover new placements.");
        }
    } else {
        links(v, p, role);
    }
}
