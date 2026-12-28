use super::{
    desk::{Control, Page},
    view::View,
};
use bevy::prelude::*;
use civic_game::{CareerAction, Skill};
use civic_ui::{GameplayIcon as Icon, panel};

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let c = v.career;
    let role = v.desk.selected;
    v.panel(parent, 57., |p| {
        v.heading(p, Icon::Journal, "Skill collection");
        v.body(
            p,
            "Learn through practice. Equip between jobs. Each skill works once per assignment.",
        );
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
            v.note(
                p,
                "Basic actions are ready. Gain practice in an unlocked profession to learn skills.",
            );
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
    let role = v.desk.selected;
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
        v.accent(p, "Finish your assignment to change or train skills.");
        v.button(p, "Quest journal", Control::Page(Page::Journal), true);
    } else if v.desk.page == Page::Preparation {
        v.body(p, "Review this offer’s targets before accepting. Equipped skills carry over between professions.");
    }
    v.note(
        p,
        format!(
            "{} / {slots} slots filled. Basic actions are always available.",
            c.toolkit.equipped.len()
        ),
    );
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
    let role = v.desk.selected;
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
        v.note(card, format!("Inactive here. Needs {target}."));
    }
    if c.job.is_some() {
        return;
    }
    if !c.learned(v.data, skill) {
        v.note(
            card,
            format!("Learn at {} practice.", skill.required(v.data)),
        );
    } else if c.toolkit.equipped.contains(&skill) {
        v.note(card, "Equipped");
    } else if c.toolkit.equipped.len() == slots {
        v.note(card, "Remove a skill to free a slot.");
    } else {
        v.button(
            card,
            "Equip",
            Control::Submit(CareerAction::Equip(skill)),
            skill.compatible(v.data, role),
        );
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
    } else if c.learned(v.data, skill) {
        v.note(
            card,
            if field {
                format!(
                    "Train at {} practice for one extra correction.",
                    skill.training_requirement(v.data)
                )
            } else {
                format!(
                    "Rank I costs 1 turn. Train at {} practice for a free action.",
                    skill.training_requirement(v.data)
                )
            },
        );
        let mentor = &skill.source.profile(v.data).contact;
        if v.desk.location.as_ref() != Some(mentor) || v.desk.page != Page::Preparation {
            v.button(
                card,
                format!("Train with {}", v.data.name(mentor).unwrap()),
                Control::Guide(skill.source),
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
