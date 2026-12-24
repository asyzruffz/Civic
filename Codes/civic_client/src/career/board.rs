use super::{
    briefing::brief,
    desk::{Control, Page},
    view::View,
};
use bevy::prelude::*;
use civic_game::{Assignment, CareerAction, Kit, Outcome, Rank};
use civic_ui::GameplayIcon as Icon;
use civic_ui::career::grid;

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    v.panel(parent, 43., |p| {
        v.heading(p, Icon::Offer, "Open assignments");
        v.note(
            p,
            "Choose a request to see where it starts and what it pays.",
        );
        let mut section = None;
        for &role in &v.desk.offers {
            let placement = v.career.delivered(role) == 0;
            if section != Some(placement) {
                v.accent(
                    p,
                    if placement {
                        "Supervised placements"
                    } else {
                        "Repeatable jobs"
                    },
                );
                section = Some(placement);
            }
            let profile = role.profile(v.data);
            let title = if placement {
                profile.placement.as_str()
            } else {
                profile.job.as_str()
            };
            v.button(
                p,
                if v.career.unlocked(role) {
                    format!("{}\n{title}", profile.name.as_str())
                } else {
                    title.to_owned()
                },
                Control::Select(role),
                role == v.desk.selected,
            );
        }
    });
    v.panel(parent, 57., |p| offer(v, p));
}

fn offer(v: &View, p: &mut ChildSpawnerCommands) {
    let role = v.desk.selected;
    let profile = role.profile(v.data);
    let c = v.career;
    let kit = v.desk.kit;
    let placement = c.delivered(role) == 0;
    if c.unlocked(role) {
        v.heading(p, v.icon(role), profile.name.as_str());
    } else {
        v.heading(p, Icon::Offer, "New placement");
    }
    if placement {
        v.accent(p, "SUPERVISED PLACEMENT   /   Full required");
        v.body(p, profile.placement.as_str());
        if !c.unlocked(role) {
            v.note(p, "Finish with a Full result to reveal the profession.");
        }
    } else {
        v.accent(p, "JOB   /   Repeatable");
        v.body(p, profile.job.as_str());
    }
    let npc = v.data.contact(&profile.contact).unwrap();
    if v.desk.location.is_none() {
        v.accent(p, format!("Speak to {}", npc.name));
    }
    v.note(
        p,
        profile
            .route
            .iter()
            .filter_map(|key| v.data.name(key))
            .chain([npc.name.as_str()])
            .collect::<Vec<_>>()
            .join("  →  "),
    );
    brief(v, p, role);
    let job = Assignment::new(v.data, role, kit, 0, 0);
    let full = c.preview(v.data, &job, Outcome::Full);
    let partial = c.preview(v.data, &job, Outcome::Partial);
    v.body(
        p,
        format!(
            "Match {} {} in {} turns. {} to finish.",
            Assignment::required(v.data, role),
            profile.target.definition(v.data).label.as_str(),
            job.turns,
            format_args!(
                "{}:{:02}",
                v.data.rules.window_seconds / 60,
                v.data.rules.window_seconds % 60
            )
        ),
    );
    v.note(p, format!("Full   +{} XP   /   {} credits   /   {} practice\nPartial   +{} XP   /   {} credits   /   {} practice",
            full.xp, full.credits, full.practice, partial.xp, partial.credits, partial.practice));
    if v.desk.location.is_none() {
        v.button(p, format!("Find {}", npc.name), Control::Guide(role), true);
        return;
    }
    p.spawn(grid(2)).with_children(|r| {
        v.button(
            r,
            if placement {
                "Start placement"
            } else {
                "Accept job"
            },
            Control::Submit(CareerAction::Begin(role, kit)),
            true,
        );
        v.button(r, "Review skills", Control::Page(Page::Preparation), false);
    });
    v.note(
        p,
        format!(
            "{} supplied free. Compact trades 1 turn for {} more credits on Full.",
            profile.kit, v.data.rules.balance.compact_bonus
        ),
    );
    p.spawn(grid(if c.rank(v.data, role) == Rank::Master {
        3
    } else {
        2
    }))
    .with_children(|r| {
        for option in [Kit::Loan, Kit::Compact, Kit::Master] {
            if option != Kit::Master || c.rank(v.data, role) == Rank::Master {
                v.button(r, option.label(), Control::Kit(option), kit == option);
            }
        }
    });
    let ready = c
        .toolkit
        .equipped
        .iter()
        .filter(|s| s.compatible(v.data, role))
        .count();
    v.accent(p, format!("{ready} compatible skills equipped"));
}
