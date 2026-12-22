use super::*;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    ui::Checked,
    ui_widgets::{Checkbox, ValueChange},
};
use civic_game::SceneRef;

#[derive(Component)]
pub(super) struct Mark(String);

pub(super) fn mark(
    event: On<ValueChange<bool>>,
    marks: Query<&Mark>,
    mut actions: MessageWriter<Action>,
) {
    if let Ok(mark) = marks.get(event.source) {
        actions.write(Action::Mark(mark.0.clone()));
    }
}

fn checkbox(p: &mut ChildSpawnerCommands, id: &str, marked: bool) {
    let mut control = p.spawn((
        Mark(id.to_owned()),
        Checkbox,
        TabIndex(0),
        Node {
            width: px(15),
            height: px(15),
            flex_shrink: 0.,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4)),
            padding: UiRect::all(px(2)),
            ..default()
        },
        BorderColor::all(if marked { MINT } else { HOVER }),
        BackgroundColor(BAR),
    ));
    if marked {
        control.insert(Checked).with_children(|p| {
            p.spawn((
                Node {
                    border_radius: BorderRadius::all(px(2)),
                    ..full_screen()
                },
                BackgroundColor(MINT),
                Pickable::IGNORE,
            ));
        });
    }
}

impl Fonts {
    pub(super) fn hierarchy(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        if lib.active().is_none() {
            self.label(p, "Create or open a scene to begin.", 13., MUTED);
            return;
        }
        p.spawn(Node {
            padding: UiRect::all(px(5)),
            overflow: Overflow::clip(),
            ..row()
        })
        .with_children(|p| {
            self.label(p, &lib.active, 15., TEXT);
        });
        if !lib.extraction_selection.is_empty() {
            p.spawn(row()).with_children(|p| {
                self.label(
                    p,
                    format!("{} marked", lib.extraction_selection.len()),
                    12.,
                    MINT,
                );
                gap(p);
                self.button(p, "Extract", Action::Extract, false);
            });
        }
        for member in &lib.members {
            let mut path = member.path.as_str();
            let mut depth = 0;
            while let Some((parent, _)) = path.rsplit_once('/') {
                if !lib.expanded.contains(parent) {
                    break;
                }
                path = parent;
                depth += 1;
            }
            if path.contains('/') {
                continue;
            }
            let id = member.path.rsplit('/').next().unwrap();
            let linked = lib.entity(member).contains::<SceneRef>();
            p.spawn(Node {
                padding: UiRect::left(px(5 + (depth * 14).min(108))),
                column_gap: px(1),
                ..row()
            })
            .with_children(|p| {
                if linked {
                    let open = lib.expanded.contains(&member.path);
                    self.disclosure(p, Action::Expand(member.path.clone()), open);
                } else {
                    p.spawn(Node {
                        width: px(18),
                        ..default()
                    });
                }
                self.tree_button(
                    p,
                    id,
                    Action::Select(member.path.clone()),
                    lib.selected == member.path,
                    if linked {
                        TreeIcon::Link
                    } else {
                        TreeIcon::Entity
                    },
                );
                if depth == 0 {
                    checkbox(p, id, lib.extraction_selection.contains(id));
                }
            });
        }
    }
}
