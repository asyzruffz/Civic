use super::{
    briefing::brief,
    desk::{Control, Page},
    view::View,
};
use bevy::prelude::*;
use civic_game::{Assignment, CareerAction, Kit, Outcome, Rank};
use civic_ui::GameplayIcon as Icon;
use civic_ui::career::grid;

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands, places: &super::atlas::Places) {
    if v.desk.location.is_some() && v.desk.offers.len() == 1 {
        v.panel(parent, 56., |p| overview(v, p, places));
        v.panel(parent, 44., |p| terms(v, p));
        return;
    }
    v.panel(parent, 43., |p| {
        v.heading(p, Icon::Offer, "Open assignments");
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
            v.choice(
                p,
                if v.career.unlocked(role) {
                    &profile.name
                } else {
                    "Placement"
                },
                title,
                Control::Select(role),
                role == v.desk.selected,
            );
        }
    });
    v.panel(parent, 57., |p| {
        overview(v, p, places);
        terms(v, p);
    });
}

fn overview(v: &View, p: &mut ChildSpawnerCommands, places: &super::atlas::Places) {
    let role = v.desk.selected;
    let profile = role.profile(v.data);
    let c = v.career;
    let placement = c.delivered(role) == 0;
    let npc = v.data.contact(&profile.contact).unwrap();
    v.heading(
        p,
        Icon::Offer,
        if placement {
            &profile.placement
        } else {
            &profile.job
        },
    );
    let kind = if placement {
        "SUPERVISED PLACEMENT"
    } else {
        "REPEATABLE JOB"
    };
    p.spawn(civic_ui::career::row()).with_children(|row| {
        row.spawn(civic_ui::badge(v.assets, kind, civic_ui::TEAL));
        if c.unlocked(role) {
            v.accent(row, &profile.name);
        }
    });
    if let Some(room) = places.address(&profile.contact) {
        v.body(p, format!("{}   •   {room}", npc.name));
    } else {
        v.body(p, &npc.name);
    }
    v.heading(p, Icon::Objective, "Required work");
    for (index, key) in profile.route.iter().enumerate() {
        let site = v.data.site(key).unwrap();
        v.body(p, format!("{}. {}", index + 1, site.name));
        v.note(p, &site.instruction);
    }
    brief(v, p, role);
    if let Some(tool) = profile.effect {
        p.spawn(civic_ui::list_item(
            v.assets,
            &profile.utility,
            tool.description(),
        ));
    }
}

fn terms(v: &View, p: &mut ChildSpawnerCommands) {
    let role = v.desk.selected;
    let profile = role.profile(v.data);
    let c = v.career;
    let kit = v.desk.kit;
    let placement = c.delivered(role) == 0;
    let npc = v.data.contact(&profile.contact).unwrap();
    v.heading(p, Icon::Deadline, "Offer details");
    let job = Assignment::new(v.data, role, kit, 0, 0);
    let full = c.preview(v.data, &job, Outcome::Full);
    let partial = c.preview(v.data, &job, Outcome::Partial);
    if v.data.uses_stations(role) {
        let supplies = profile
            .route
            .iter()
            .filter(|k| v.data.site(k).is_some_and(|s| s.task.manual()))
            .count();
        let seconds = v.data.rules.window_seconds;
        p.spawn(civic_ui::career::row()).with_children(|r| {
            r.spawn(civic_ui::badge(
                v.assets,
                format!("{}:{:02}", seconds / 60, seconds % 60),
                civic_ui::INK,
            ));
            v.body(
                r,
                format!("{} steps   •   Hand in to {}", job.required, npc.name),
            );
        });
        if supplies > 0 {
            v.note(
                p,
                format!("Site stock   •   {} ×{supplies}", profile.supply),
            );
        }
        let mut preview = c.clone();
        match preview.apply(v.data, CareerAction::Begin(role, kit), 0, 0) {
            Ok(()) => {
                let gear = if preview.job.as_ref().is_some_and(|j| j.field.borrowed) {
                    "on loan"
                } else {
                    "equipped"
                };
                let peak = profile
                    .route
                    .iter()
                    .filter_map(|key| v.data.item(&v.data.site(key)?.produces))
                    .map(|d| d.size.spaces())
                    .max()
                    .unwrap_or(0);
                let free = preview
                    .inventory
                    .space(v.data, civic_game::Location::Bag)
                    .free();
                v.note(
                    p,
                    format!("{} {gear}   •   {free} free / {peak} needed", profile.kit),
                );
            }
            Err(error) => v.note(p, error.reason()),
        }
    } else {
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
    }
    v.heading(p, Icon::Reward, "Rewards");
    for (label, amount) in [("Full", full), ("Partial", partial)] {
        p.spawn(civic_ui::career::row()).with_children(|row| {
            row.spawn(civic_ui::badge(
                v.assets,
                label,
                if label == "Full" {
                    civic_ui::TEAL
                } else {
                    civic_ui::INK
                },
            ));
            v.note(
                row,
                format!(
                    "+{} XP   /   {} credits   /   {} practice",
                    amount.xp, amount.credits, amount.practice
                ),
            );
        });
    }
    if v.desk.location.as_deref() != Some(profile.contact.as_str()) {
        v.button(p, format!("Find {}", npc.name), Control::Guide(role), true);
        return;
    }
    if c.active != role && c.unlocked(role) {
        v.button(
            p,
            format!("Switch to {}", profile.name),
            Control::Review(CareerAction::Switch(role)),
            false,
        );
    }
    if v.data.uses_stations(role) {
        let effect = match kit {
            Kit::Loan => "1 correction".into(),
            Kit::Master => "2 corrections".into(),
            Kit::Compact => format!("+{} credits on Full", v.data.rules.balance.compact_bonus),
        };
        v.accent(p, format!("{}   •   {effect}", kit.label()));
    } else {
        v.note(
            p,
            format!(
                "{} supplied   •   Compact   −1 turn / +{} credits on Full",
                profile.kit, v.data.rules.balance.compact_bonus
            ),
        );
    }
    p.spawn(grid(if c.rank(v.data, role) == Rank::Master {
        3
    } else {
        2
    }))
    .with_children(|r| {
        for option in [Kit::Loan, Kit::Compact, Kit::Master] {
            if option != Kit::Master || c.rank(v.data, role) == Rank::Master {
                v.segment(
                    r,
                    option.label(),
                    option as usize,
                    kit == option,
                    Control::Kit(option),
                );
            }
        }
    });
    let ready = c
        .toolkit
        .equipped
        .iter()
        .filter(|s| s.compatible(v.data, role))
        .count();
    if ready > 0 {
        v.accent(p, format!("{ready} compatible skills"));
    }
    p.spawn(grid(2)).with_children(|r| {
        v.button(
            r,
            if placement {
                "Start placement"
            } else {
                "Accept job"
            },
            if c.active != role && c.unlocked(role) {
                Control::Review(CareerAction::Begin(role, kit))
            } else {
                Control::Submit(CareerAction::Begin(role, kit))
            },
            true,
        );
        r.spawn(Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child((
            civic_ui::text_link(v.assets, "Skills and training"),
            bevy::input_focus::tab_navigation::TabIndex(0),
            Control::Page(Page::Preparation),
        ));
    });
}
