use super::{controls::*, layout::*};
use bevy::prelude::*;
use civic_game::{CareerAction, Profession, SLOTS, Skill, TRAINING_COST};
use civic_ui::GameplayIcon as Icon;

pub(super) fn show(v: &View, parent: &mut ChildSpawnerCommands) {
    let c = v.career;
    let role = v.desk.selected;
    v.panel(parent, 57., |p| {
        v.heading(p, Icon::Journal, "Skill collection");
        v.body(
            p,
            "Learn through practice. Equip between jobs. Each skill works once per assignment.",
        );
        let mut skills = Profession::ALL
            .iter()
            .copied()
            .flat_map(Skill::pair)
            .filter(|s| c.learned(*s) || (s.source == role && c.unlocked(role)))
            .collect::<Vec<_>>();
        skills.sort_by_key(|s| {
            (
                !s.compatible(v.data, role),
                !c.learned(*s),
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
            p.spawn(civic_ui::panel(v.assets)).with_children(|card| {
                v.accent(
                    card,
                    format!(
                        "{}   /   {}",
                        skill.name(v.data),
                        skill.source.profile(v.data).name.as_str()
                    ),
                );
                v.body(card, skill.effect(v.data).description());
                let target = skill.source.profile(v.data).target.label();
                if skill.compatible(v.data, role) {
                    v.accent(card, format!("Compatible  •  {target}"));
                } else {
                    v.note(card, format!("Inactive here. Needs {target}."));
                }
                if c.job.is_some() {
                    return;
                }
                if !c.learned(skill) {
                    v.note(card, format!("Learn at {} practice.", skill.required()));
                } else if c.toolkit.equipped.contains(&skill) {
                    v.note(card, "Equipped");
                } else if c.toolkit.equipped.len() == SLOTS {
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
                    v.accent(card, "Rank II   •   Free action");
                } else if c.learned(skill) {
                    v.note(
                        card,
                        format!(
                            "Rank I costs 1 turn. Train at {} practice for a free action.",
                            skill.training_requirement()
                        ),
                    );
                    if c.can_train(skill).is_ok() {
                        v.button(
                            card,
                            format!("Train rank II   /   {TRAINING_COST} credits"),
                            Control::Submit(CareerAction::Train(skill)),
                            false,
                        );
                    } else {
                        v.note(
                            card,
                            format!(
                                "{} practice   /   {TRAINING_COST} credits required",
                                c.practice(skill.source)
                            ),
                        );
                    }
                }
            });
        }
    });
    v.panel(parent, 43., |p| {
        if c.unlocked(role) { v.heading(p, icon(role), format!("{} toolkit", role.profile(v.data).name.as_str())); } else { v.heading(p, Icon::Inventory, "Placement toolkit"); }
        if c.job.is_some() {
            v.accent(p, "Finish your assignment to change or train skills.");
            v.button(p, "Quest journal", Control::Page(Page::Journal), true);
        } else if v.desk.page == Page::Preparation {
            v.body(p, "Review this offer’s targets before accepting. Equipped skills carry over between professions.");
        }
        v.note(
            p,
            format!(
                "{} / {SLOTS} slots filled. Basic actions are always available.",
                c.toolkit.equipped.len()
            ),
        );
        for i in 0..SLOTS {
            let skill = c.toolkit.equipped.get(i);
            v.slot(p, skill.map(|s|(icon(s.source), s.name(v.data))),
                skill.filter(|_|c.job.is_none()).map(|&s| Control::Submit(CareerAction::Remove(s))));
        }
    });
}
