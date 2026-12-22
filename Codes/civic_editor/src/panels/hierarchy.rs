use super::*;
use crate::inspector::Edit;
use bevy::{
    input_focus::tab_navigation::TabIndex,
    text::EditableText,
    ui::Checked,
    ui_widgets::{Checkbox, ValueChange},
};
use civic_game::SceneRef;

#[derive(Resource, Default)]
pub(super) struct Search(String);

#[derive(Component)]
pub(super) struct QueryField;

#[derive(Component)]
pub(super) struct AssetRow(String);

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

pub(super) fn filter(
    input: Query<&EditableText, (With<QueryField>, Changed<EditableText>)>,
    mut search: ResMut<Search>,
    mut rows: Query<(&AssetRow, &mut Node)>,
) {
    let Ok(input) = input.single() else { return };
    search.0 = input.value().to_string();
    let query = search.0.trim().to_lowercase();
    for (row, mut node) in &mut rows {
        node.display = if row.0.contains(&query) {
            Display::Flex
        } else {
            Display::None
        };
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
                column_gap: px(5),
                ..row()
            })
            .with_children(|p| {
                if depth == 0 {
                    checkbox(p, id, lib.extraction_selection.contains(id));
                }
                if linked {
                    let open = lib.expanded.contains(&member.path);
                    self.button(
                        p,
                        if open { "−" } else { "+" },
                        Action::Expand(member.path.clone()),
                        open,
                    );
                } else {
                    p.spawn(Node {
                        width: px(25),
                        ..default()
                    });
                }
                self.button(
                    p,
                    id,
                    Action::Select(member.path.clone()),
                    lib.selected == member.path,
                );
            });
        }
    }

    pub(super) fn search_bar(&self, p: &mut ChildSpawnerCommands, search: &Search, count: usize) {
        p.spawn((
            Node {
                padding: UiRect::axes(px(12), px(9)),
                ..column()
            },
            BackgroundColor(BAR),
        ))
        .with_children(|p| {
            p.spawn(row()).with_children(|p| {
                self.section(p, "Scene assets");
                gap(p);
                self.label(p, count.to_string(), 12., MUTED);
            });
            p.spawn(row()).with_children(|p| {
                self.label(p, "Filter", 12., MUTED);
                p.spawn((QueryField, self.textbox(search.0.clone(), 204.)));
            });
        });
    }

    pub(super) fn assets(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        for (key, file) in &lib.files {
            p.spawn((AssetRow(key.to_lowercase()), row()))
                .with_children(|p| {
                    self.button(p, key, Action::Open(key.clone()), key == &lib.active);
                    if file.dirty() {
                        self.label(p, "*", 15., GOLD);
                    }
                    if key != &lib.active && lib.active().is_some() {
                        self.button(p, "+", Action::Change(Edit::New(Some(key.clone()))), false);
                        if lib.generator.owner == lib.active && !lib.generator.pitches.is_empty() {
                            self.button(
                                p,
                                "G",
                                Action::Candidate(key.clone()),
                                lib.generator.candidates.contains_key(key),
                            );
                        }
                    }
                });
        }
    }
}
