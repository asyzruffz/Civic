use super::CareerView as View;
use crate::{
    panels::{Control, Page},
    quests,
};
use bevy::prelude::*;
use civic_game::{CareerAction, Skill};
use civic_ui::{GameplayIcon as Icon, panel};

pub(crate) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let c = v.career;
    let role = v.browse.selected;
    v.panel(parent, 57., |p| {
        v.heading(p, Icon::Journal, "Skill collection");
        let mut skills = v
            .data
            .professions()
            .flat_map(Skill::pair)
            .filter(|s| c.learned(v.data, *s) || (s.source == role && c.unlocked(role)))
            .collect::<Vec<_>>();
        skills.sort_by_key(|s| {
            (
                !s.compatible(v.data, role),
                !c.learned(v.data, *s),
                s.source != role,
            )
        });
        if skills.is_empty() {
            v.note(p, "No skills learned");
        }
        for skill in skills {
            p.spawn(panel(v.assets)).with_children(|card| {
                skill_card(v, card, skill);
            });
        }
    });
    v.panel(parent, 43., |p| toolkit(v, p));
}

fn toolkit(v: &View, p: &mut ChildSpawnerCommands) {
    let c = v.career;
    let role = v.browse.selected;
    let slots = v.data.rules.balance.slots;
    if c.unlocked(role) {
        v.heading(
            p,
            v.icon(role),
            format!("{} toolkit", role.profile(v.data).name.as_str()),
        );
    } else {
        v.heading(p, Icon::Inventory, "Placement toolkit");
    }
    if c.job.is_some() {
        v.accent(p, "Loadout locked during work");
        v.link(p, "Quest journal", Control::Page(Page::Journal));
    }
    v.note(
        p,
        format!("{} / {slots} slots filled", c.toolkit.equipped.len()),
    );
    p.spawn(civic_ui::progress(
        v.assets,
        c.toolkit.equipped.len() as f32 / slots.max(1) as f32,
    ));
    for i in 0..slots {
        let skill = c.toolkit.equipped.get(i);
        v.slot(
            p,
            skill.map(|s| (v.icon(s.source), s.name(v.data))),
            skill
                .filter(|_| c.job.is_none())
                .map(|&s| Control::Submit(CareerAction::Remove(s))),
        );
    }
}

fn skill_card(v: &View, card: &mut ChildSpawnerCommands, skill: Skill) {
    let c = v.career;
    let role = v.browse.selected;
    let slots = v.data.rules.balance.slots;
    let training_cost = v.data.rules.balance.training_cost;
    v.accent(
        card,
        format!(
            "{}   /   {}",
            skill.name(v.data),
            skill.source.profile(v.data).name.as_str()
        ),
    );
    let field = v.data.uses_stations(role);
    if field {
        let amount = if skill.effect(v.data) == civic_game::Effect::Finish {
            2
        } else {
            1
        };
        v.body(card, format!("Quality allowance   +{amount} when equipped"));
    } else {
        v.body(card, skill.effect(v.data).description());
    }
    let target = skill
        .source
        .profile(v.data)
        .target
        .definition(v.data)
        .label
        .as_str();
    if skill.compatible(v.data, role) {
        v.accent(card, format!("Compatible  •  {target}"));
    } else {
        v.note(card, format!("Inactive   •   {target} only"));
    }
    let equipped = c.toolkit.equipped.contains(&skill);
    if equipped {
        let label = if !skill.compatible(v.data, role) {
            "Equipped   •   Inactive"
        } else if field {
            "Equipped   •   Passive"
        } else if c.job.as_ref().is_some_and(|j| j.used.contains(&skill)) {
            "Spent"
        } else {
            "Equipped   •   1 use"
        };
        card.spawn(civic_ui::career::row())
            .with_child(civic_ui::badge(v.assets, label, civic_ui::TEAL));
    } else if !c.learned(v.data, skill) {
        v.note(
            card,
            format!(
                "{} / {} practice",
                c.practice(skill.source),
                skill.required(v.data)
            ),
        );
        card.spawn(civic_ui::progress(
            v.assets,
            c.practice(skill.source) as f32 / skill.required(v.data).max(1) as f32,
        ));
    } else if c.job.is_none() {
        if c.toolkit.equipped.len() == slots {
            v.note(card, "Toolkit full");
        } else {
            v.button(
                card,
                "Equip",
                Control::Submit(CareerAction::Equip(skill)),
                skill.compatible(v.data, role),
            );
        }
    }
    if c.toolkit.upgraded.contains(&skill) {
        v.accent(
            card,
            if field {
                "Rank II   •   One extra correction"
            } else {
                "Rank II   •   Free action"
            },
        );
    } else if c.learned(v.data, skill) && c.job.is_none() {
        v.note(
            card,
            if field {
                format!(
                    "Rank II   •   {} practice   /   +1 correction",
                    skill.training_requirement(v.data)
                )
            } else {
                format!(
                    "Rank II   •   {} practice   /   Free action",
                    skill.training_requirement(v.data)
                )
            },
        );
        let mentor = &skill.source.profile(v.data).contact;
        if v.browse.location.as_ref() != Some(mentor)
            || v.panel_navigation.page != Page::Preparation
        {
            v.button(
                card,
                format!("Train with {}", v.data.name(mentor).unwrap()),
                quests::Choice::Guide(skill.source),
                false,
            );
        } else if c.can_train(v.data, skill).is_ok() {
            v.button(
                card,
                format!("Train rank II   /   {training_cost} credits"),
                Control::Submit(CareerAction::Train(skill)),
                false,
            );
        } else {
            v.note(
                card,
                format!(
                    "{} practice   /   {training_cost} credits required",
                    c.practice(skill.source)
                ),
            );
        }
    }
}
