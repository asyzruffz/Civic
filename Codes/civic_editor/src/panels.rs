use crate::{
    controls::Action,
    document::Library,
    gizmo::{AXIS_COLORS, Tool},
    inspector::{Edit, Field},
    viewport::View,
};
use bevy::{
    input::mouse::AccumulatedMouseScroll,
    input_focus::tab_navigation::{TabGroup, TabIndex},
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::{InteractionDisabled, ScrollPosition},
    ui_widgets::TextInput,
};
use bevy::{
    picking::hover::Hovered,
    ui::Pressed,
    ui_widgets::{Activate, Button},
};
use civic_game::{
    InteractionPoint, LocalId, Placement, PlayerSpawn, SceneRef, Socket, SolidBox, VisualKey,
};

pub const LEFT: f32 = 242.;
pub const RIGHT: f32 = 290.;
pub const HEADER: f32 = 60.;
pub const FOOTER: f32 = 40.;
const BAR: Color = Color::srgb_u8(20, 25, 33);
const PANEL: Color = Color::srgb_u8(28, 34, 44);
const SURFACE: Color = Color::srgb_u8(43, 52, 66);
const HOVER: Color = Color::srgb_u8(58, 73, 90);
const MINT: Color = Color::srgb_u8(99, 226, 198);
const ACTIVE: Color = Color::srgb_u8(29, 76, 74);
const TEXT: Color = Color::srgb_u8(231, 238, 244);
const MUTED: Color = Color::srgb_u8(160, 176, 195);
const GOLD: Color = Color::srgb_u8(255, 186, 100);

#[derive(Component)]
pub struct Chrome;

#[derive(Component)]
pub struct FileName;

#[derive(Component)]
pub struct Toolbar;

#[derive(Component)]
pub struct Input {
    pub field: Field,
    pub initial: String,
}

#[derive(Component)]
pub struct Control {
    action: Action,
    base: Color,
}

#[derive(Component)]
pub struct Side(bool);

#[derive(Resource)]
pub struct Fonts(Handle<Font>, Handle<Font>);

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self(
            assets.load("Fonts/Inter/Inter-Regular.ttf"),
            assets.load("Fonts/Inter/Inter-SemiBold.ttf"),
        )
    }
}

fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(6),
        flex_shrink: 0.,
        ..default()
    }
}

fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        flex_shrink: 0.,
        ..default()
    }
}

fn gap(parent: &mut ChildSpawnerCommands) {
    parent.spawn(Node {
        flex_grow: 1.,
        ..default()
    });
}

fn rule(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Node {
            height: px(1),
            flex_shrink: 0.,
            margin: UiRect::vertical(px(5)),
            ..default()
        },
        BackgroundColor(SURFACE),
    ));
}

impl Fonts {
    fn font(&self, size: f32, bold: bool) -> TextFont {
        TextFont {
            font: if bold { self.1.clone() } else { self.0.clone() }.into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }

    fn label(&self, p: &mut ChildSpawnerCommands, s: impl Into<String>, size: f32, color: Color) {
        p.spawn((
            Text::new(s),
            self.font(size, size >= 15. || size <= 11.),
            TextColor(color),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.,
                ..default()
            },
            Pickable::IGNORE,
        ));
    }

    fn button(
        &self,
        p: &mut ChildSpawnerCommands,
        s: impl Into<String>,
        action: Action,
        active: bool,
    ) {
        let primary = matches!(action, Action::Save);
        let list = matches!(action, Action::Select(_) | Action::Open(_));
        let base = if primary {
            MINT
        } else if active {
            ACTIVE
        } else if list {
            PANEL
        } else {
            SURFACE
        };
        let color = if primary {
            BAR
        } else if active {
            MINT
        } else {
            TEXT
        };
        let enabled = !matches!(action, Action::Disabled);
        let mut e = p.spawn((
            Button,
            Hovered::default(),
            Control { action, base },
            Node {
                height: px(31),
                min_width: px(30),
                flex_shrink: 0.,
                flex_grow: if list { 1. } else { 0. },
                padding: UiRect::horizontal(px(10)),
                border_radius: BorderRadius::all(px(5)),
                overflow: Overflow::clip(),
                justify_content: if list {
                    JustifyContent::Start
                } else {
                    JustifyContent::Center
                },
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(base),
        ));
        if !enabled {
            e.insert(InteractionDisabled);
        }
        e.with_children(|p| {
            self.label(
                p,
                s,
                13.,
                if enabled {
                    color
                } else {
                    Color::srgb_u8(114, 126, 143)
                },
            )
        });
    }

    fn field(&self, p: &mut ChildSpawnerCommands, name: &str, field: Field, value: impl ToString) {
        let value = value.to_string();
        p.spawn(row()).with_children(|p| {
            p.spawn(Node {
                width: px(80),
                ..row()
            })
            .with_children(|p| self.label(p, name, 13., MUTED));
            self.input(p, field, value, 165.);
        });
    }

    fn input(&self, p: &mut ChildSpawnerCommands, field: Field, value: String, width: f32) {
        p.spawn((
            Input {
                field,
                initial: value.clone(),
            },
            self.textbox(value, width),
        ));
    }

    fn textbox(&self, value: String, width: f32) -> impl Bundle {
        (
            TextInput,
            EditableText::new(value),
            TextLayout::no_wrap(),
            TextCursorStyle::default(),
            TabIndex(0),
            self.font(if width < 80. { 12. } else { 13. }, false),
            TextColor(TEXT),
            BackgroundColor(BAR),
            Node {
                width: px(width),
                height: px(32),
                padding: UiRect::axes(px(6), px(7)),
                border_radius: BorderRadius::all(px(4)),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
        )
    }

    fn vector(&self, p: &mut ChildSpawnerCommands, name: &str, field: fn(usize) -> Field, v: Vec3) {
        self.label(p, name, 12., MUTED);
        p.spawn(row()).with_children(|p| {
            for (i, axis) in ["X", "Y", "Z"].into_iter().enumerate() {
                self.label(p, axis, 12., AXIS_COLORS[i]);
                // Only changed fields are applied. A compact initial string leaves
                // the stored f32 untouched when another component is edited.
                let value = v[i];
                let text = if value.abs() >= 10000. || (value != 0. && value.abs() < 0.001) {
                    format!("{value:.1e}")
                } else {
                    format!("{value:.3}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                };
                self.input(p, field(i), text, 65.);
            }
        });
    }

    fn dialog(&self, base: &mut ChildSpawnerCommands, dialog: &crate::document::FileDialog) {
        let mut paths = std::fs::read_dir(&dialog.folder)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir() || (!dialog.create && p.to_string_lossy().ends_with(".scn.ron")))
            .collect::<Vec<_>>();
        paths.sort_by_key(|p| (!p.is_dir(), p.clone()));
        base.spawn((
            Node {
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.03, 0.05, 0.09, 0.60)),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(560),
                    padding: UiRect::all(px(20)),
                    border_radius: BorderRadius::all(px(10)),
                    ..column()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|p| {
                self.label(
                    p,
                    if dialog.extract {
                        "Extract selected"
                    } else if dialog.create {
                        "New scene"
                    } else {
                        "Open scene"
                    },
                    19.,
                    TEXT,
                );
                p.spawn(Node {
                    overflow: Overflow::clip(),
                    ..row()
                })
                .with_children(|p| {
                    if let Some(up) = dialog.folder.parent() {
                        self.button(p, "Up", Action::Browse(up.to_owned()), false);
                    }
                    self.label(
                        p,
                        dialog
                            .folder
                            .display()
                            .to_string()
                            .trim_start_matches(r"\\?\"),
                        13.,
                        MUTED,
                    );
                });
                for path in paths.iter().skip(dialog.page * 6).take(6) {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    self.button(
                        p,
                        if path.is_dir() {
                            format!("{name}  /")
                        } else {
                            name.into_owned()
                        },
                        Action::Browse(path.clone()),
                        false,
                    );
                }
                if paths.len() > 6 {
                    p.spawn(row()).with_children(|p| {
                        if dialog.page > 0 {
                            self.button(p, "Previous", Action::Page(dialog.page - 1), false);
                        }
                        if (dialog.page + 1) * 6 < paths.len() {
                            self.button(p, "Next", Action::Page(dialog.page + 1), false);
                        }
                    });
                }
                rule(p);
                self.label(
                    p,
                    if dialog.create {
                        "Scene key or path  /  .scn.ron is added automatically"
                    } else {
                        "Scene file or full path"
                    },
                    13.,
                    MUTED,
                );
                p.spawn((FileName, self.textbox(dialog.text.clone(), 520.)));
                p.spawn(row()).with_children(|p| {
                    self.button(p, "Cancel", Action::Cancel, false);
                    gap(p);

                    self.button(
                        p,
                        if dialog.extract {
                            "Extract"
                        } else if dialog.create {
                            "New scene"
                        } else {
                            "Open"
                        },
                        Action::Apply,
                        true,
                    );
                });
            });
        });
    }

    fn hierarchy(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        self.label(p, "SCENE HIERARCHY", 11., MUTED);
        self.label(p, &lib.active, 17., TEXT);
        for member in &lib.members {
            let e = lib.entity(member);
            let id = member.path.split('/').next_back().unwrap_or_default();
            let depth = member.path.matches('/').count();
            let prefix = if e.contains::<SceneRef>() {
                "↳"
            } else if e.contains::<Socket>() {
                "○"
            } else {
                "◇"
            };
            p.spawn(Node {
                padding: UiRect::left(px((depth * 14).min(110) as f32)),
                ..row()
            })
            .with_children(|p| {
                if depth == 0 {
                    self.button(
                        p,
                        if lib.extraction_selection.contains(&member.path) {
                            "[x]"
                        } else {
                            "[ ]"
                        },
                        Action::Mark(member.path.clone()),
                        false,
                    );
                }
                self.button(
                    p,
                    format!("{prefix}   {id}"),
                    Action::Select(member.path.clone()),
                    lib.selected == member.path,
                );
            });
        }
        self.button(p, "+  Entity", Action::Change(Edit::New(None)), false);
        self.button(
            p,
            "Extract selected",
            if lib.extraction_selection.is_empty() {
                Action::Disabled
            } else {
                Action::Extract
            },
            false,
        );
        rule(p);
        self.label(p, "PROCEDURAL SCENES", 11., MUTED);
        self.button(p, "Use marked as pitches", Action::CapturePitches, false);
        if lib.generator.owner == lib.active && !lib.generator.pitches.is_empty() {
            self.label(
                p,
                format!(
                    "{} pitches  /  seed {}",
                    lib.generator.pitches.len(),
                    lib.generator.seed
                ),
                12.,
                MUTED,
            );
            if let Some(pitch) = lib
                .generator
                .pitches
                .iter()
                .find(|pitch| pitch.id == lib.selected)
            {
                self.label(
                    p,
                    format!(
                        "{}  /  {}  /  {}",
                        pitch.id,
                        if lib.generator.disabled.contains(&pitch.id) {
                            "disabled"
                        } else {
                            "enabled"
                        },
                        pitch.pinned.as_deref().unwrap_or("unpinned"),
                    ),
                    12.,
                    MUTED,
                );
            }
            self.label(p, "Use G to select candidate scenes", 12., MUTED);
            for (key, weight) in &lib.generator.candidates {
                self.label(p, key, 12., TEXT);
                p.spawn(row()).with_children(|p| {
                    self.label(p, format!("Weight {weight}"), 12., TEXT);
                    self.button(p, "−", Action::CandidateWeight(key.clone(), -1), false);
                    self.button(p, "+", Action::CandidateWeight(key.clone(), 1), false);
                });
            }
            p.spawn(row()).with_children(|p| {
                self.button(p, "Preview", Action::Generate, false);
                self.button(p, "Reroll", Action::Reroll, false);
            });
            p.spawn(row()).with_children(|p| {
                self.button(p, "Pin", Action::PinPitch, false);
                self.button(p, "Toggle pitch", Action::TogglePitch, false);
            });
            p.spawn(row()).with_children(|p| {
                self.button(p, "Bake", Action::Bake, false);
                self.button(p, "Clear generator", Action::ClearPreview, false);
            });
            for diagnostic in &lib.generator.diagnostics {
                self.label(p, diagnostic, 12., GOLD);
            }
        }
        rule(p);
        if let Some(file) = lib.active() {
            self.button(
                p,
                if file.doc.info().bounds.is_some() {
                    "Remove bounds"
                } else {
                    "Add bounds (38)"
                },
                Action::ToggleBounds,
                false,
            );
            if let Some(bounds) = file.doc.info().bounds {
                for (axis, label) in ["X", "Y", "Z"].into_iter().enumerate() {
                    p.spawn(row()).with_children(|p| {
                        self.label(p, format!("{label}  {:.1}", bounds[axis]), 12., MUTED);
                        gap(p);
                        self.button(p, "−", Action::ResizeBounds(axis, -1.), false);
                        self.button(p, "+", Action::ResizeBounds(axis, 1.), false);
                    });
                }
            }
        }
        self.label(p, "SCENE LIBRARY", 11., MUTED);
        for (key, file) in &lib.files {
            p.spawn(row()).with_children(|p| {
                self.button(
                    p,
                    format!("{}{}", key, if file.dirty() { "  *" } else { "" }),
                    Action::Open(key.clone()),
                    key == &lib.active,
                );
                if key != &lib.active {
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
        self.label(p, "Open a scene or + to place a link", 12., MUTED);
    }

    fn inspector(&self, p: &mut ChildSpawnerCommands, lib: &Library) {
        self.label(p, "INSPECTOR", 11., MUTED);
        let Some(member) = lib.member() else {
            self.label(p, "Select an entity", 17., TEXT);
            if let Some(file) = lib.active() {
                self.label(
                    p,
                    format!("Format   v{}", file.doc.info().version),
                    13.,
                    MUTED,
                );
                self.label(
                    p,
                    format!("{} local entities", file.doc.entities.len()),
                    13.,
                    MUTED,
                );
            }
            return;
        };
        let entity = lib.entity(member);
        let id = &entity.get::<LocalId>().unwrap().0;
        self.label(p, id, 19., TEXT);
        if member.source != lib.active {
            self.label(p, "LINKED  /  READ ONLY", 11., GOLD);
            self.label(p, &member.source, 14., MUTED);
            self.label(
                p,
                format!("World   {:.2}", member.pose.translation()),
                13.,
                TEXT,
            );
            if let Some(key) = entity.get::<VisualKey>() {
                self.label(p, &key.0, 13., MINT);
            }
            if let Some(shape) = entity.get::<SolidBox>() {
                self.label(p, format!("Half size   {}", shape.half_size), 13., TEXT);
            }
            if let Some(s) = entity.get::<Socket>() {
                self.label(p, format!("Socket   {}", s.kind), 13., TEXT);
            }
            self.button(p, "Open source", Action::Source, true);
            return;
        }
        self.field(p, "Local ID", Field::Id, id);
        rule(p);
        self.label(p, "TRANSFORM", 11., MUTED);
        let pose = entity.get::<Placement>().unwrap();
        self.vector(p, "Translation", Field::Translation, pose.translation);
        self.vector(
            p,
            "Rotation (degrees)",
            Field::Rotation,
            pose.rotation_degrees,
        );
        self.vector(p, "Scale", Field::Scale, pose.scale);
        if let Some(link) = entity.get::<SceneRef>() {
            rule(p);
            self.label(p, "LINKED SCENE", 11., MINT);
            self.field(p, "Key", Field::Link, &link.key);
            self.button(p, "Open source", Action::Source, true);
        }
        if let Some(shape) = entity.get::<SolidBox>() {
            rule(p);
            self.label(p, "SOLID BOX", 11., MUTED);
            self.vector(p, "Offset", Field::Offset, shape.offset);
            self.vector(p, "Half size", Field::Half, shape.half_size);
        }
        if let Some(key) = entity.get::<VisualKey>() {
            self.field(p, "Visual", Field::Visual, &key.0);
        }
        if let Some(s) = entity.get::<Socket>() {
            self.field(p, "Socket", Field::Socket, &s.kind);
        }
        if let Some(i) = entity.get::<InteractionPoint>() {
            self.field(p, "Dialogue", Field::Dialogue, &i.dialogue);
            self.field(p, "Range", Field::Range, i.range);
        }
        if entity.contains::<PlayerSpawn>() {
            self.label(p, "PLAYER SPAWN", 11., MINT);
        }
        self.button(p, "Apply fields    Enter", Action::Apply, true);
        rule(p);
        self.label(p, "COMPONENTS", 11., MUTED);
        for pair in [
            [
                ("Box", entity.contains::<SolidBox>(), Edit::ToggleBox),
                ("Visual", entity.contains::<VisualKey>(), Edit::ToggleVisual),
            ],
            [
                ("Spawn", entity.contains::<PlayerSpawn>(), Edit::ToggleSpawn),
                ("Socket", entity.contains::<Socket>(), Edit::ToggleSocket),
            ],
        ] {
            p.spawn(row()).with_children(|p| {
                for (label, has, edit) in pair {
                    self.button(
                        p,
                        format!("{}  {label}", if has { "−" } else { "+" }),
                        Action::Change(edit),
                        false,
                    );
                }
            });
        }
        self.button(
            p,
            if entity.contains::<InteractionPoint>() {
                "− Interact"
            } else {
                "+ Interact"
            },
            Action::Change(Edit::ToggleInteraction),
            false,
        );
        rule(p);
        p.spawn(row()).with_children(|p| {
            self.button(p, "Duplicate", Action::Change(Edit::Duplicate), false);
            self.button(p, "Delete", Action::Change(Edit::Delete), false);
        });
    }
}

pub fn build(
    mut commands: Commands,
    lib: Res<Library>,
    fonts: Res<Fonts>,
    mut last: Local<Option<u64>>,
    old: Query<Entity, With<Chrome>>,
    scroll: Query<(&Side, &ScrollPosition)>,
) {
    if *last == Some(lib.revision) {
        return;
    }
    *last = Some(lib.revision);
    for id in &old {
        commands.entity(id).despawn();
    }
    commands
        .spawn((
            Chrome,
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .with_children(|base| {
            if let Some(dialog) = &lib.dialog {
                fonts.dialog(base, dialog);
                return;
            }
            for left in [true, false] {
                let offset = scroll
                    .iter()
                    .find(|(side, _)| side.0 == left)
                    .map(|(_, s)| s.0)
                    .unwrap_or_default();
                base.spawn((
                    Side(left),
                    ScrollPosition(offset),
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(HEADER),
                        bottom: px(FOOTER),
                        left: if left { px(0) } else { Val::Auto },
                        right: if left { Val::Auto } else { px(0) },
                        width: px(if left { LEFT } else { RIGHT }),
                        padding: UiRect::all(px(16)),
                        overflow: Overflow::scroll_y(),
                        ..column()
                    },
                    BackgroundColor(PANEL),
                ))
                .with_children(|p| {
                    if left {
                        fonts.hierarchy(p, &lib)
                    } else {
                        fonts.inspector(p, &lib)
                    }
                });
            }
        });
}

// Keep text inputs alive when showing validation errors or confirming a close.
pub fn toolbar(
    mut commands: Commands,
    lib: Res<Library>,
    fonts: Res<Fonts>,
    view: Res<View>,
    old: Query<Entity, With<Toolbar>>,
) {
    if !lib.is_changed() {
        return;
    }
    for id in &old {
        commands.entity(id).despawn();
    }
    let file = lib.active();
    commands.spawn((Toolbar,Pickable::IGNORE,Node{width:percent(100),height:percent(100),..default()})).with_children(|base|{
        base.spawn((Node{position_type:PositionType::Absolute,width:percent(100),height:px(HEADER),
            padding:UiRect::horizontal(px(15)),..row()},BackgroundColor(BAR))).with_children(|p|{
            fonts.label(p,"CIVIC",17.,MINT);

            gap(p);
            if lib.confirm_close {
                fonts.label(p,"Discard all unsaved changes?",14.,GOLD);
                fonts.button(p,"Keep editing",Action::Cancel,false);
                fonts.button(p,"Discard and exit",Action::Quit,false);
            } else if lib.dialog.is_some() {
                fonts.label(p,"Scene Editor",15.,TEXT);
            } else {
                fonts.button(p,"New",Action::NewFile,false);
                fonts.button(p,"Open",Action::OpenFile,false);
                fonts.button(p,"Undo",if file.is_some_and(|f|f.can_undo()) {Action::Undo}else{Action::Disabled},false);
                fonts.button(p,"Redo",if file.is_some_and(|f|f.can_redo()) {Action::Redo}else{Action::Disabled},false);
                gap(p);
                for (name,tool) in [("Move",Tool::Move),("Rotate",Tool::Rotate),("Scale",Tool::Scale)]{
                    fonts.button(p,name,Action::Tool(tool),view.tool==tool);
                }
                gap(p);
                fonts.button(p,if view.top {"Orbit"}else{"Top"},Action::Top,view.top);
                fonts.button(p,"Frame",Action::Frame,false);
                fonts.button(p,"Grid",Action::Grid,view.grid);
                fonts.button(p,"Solids",Action::Solids,view.solids);
                fonts.button(p,"Snap",Action::Snap,view.snap);
                gap(p);
                fonts.button(p,"Validate",Action::Validate,false);
                fonts.button(p,if file.is_some_and(|f|f.dirty()) {"Save *"}else{"Save"},Action::Save,false);
            }
        });
        base.spawn((Node{position_type:PositionType::Absolute,bottom:px(0),height:px(FOOTER),width:percent(100),padding:UiRect::horizontal(px(15)),overflow:Overflow::clip(),..row()},BackgroundColor(BAR))).with_children(|p|{
            fonts.label(p,if lib.problem {"CHECK"}else{"SCENE"},11.,if lib.problem {GOLD}else{MINT});
            fonts.label(p,&lib.status,13.,if lib.problem {GOLD}else{TEXT});
            gap(p);
            fonts.label(p,"W E R   Tools    /    RMB   Orbit    /    MMB   Pan    /    Wheel   Zoom    /    F   Focus",12.,MUTED);
        });
    });
}

pub fn activate(
    event: On<Activate>,
    controls: Query<&Control>,
    mut actions: MessageWriter<Action>,
) {
    if let Ok(button) = controls.get(event.event_target()) {
        actions.write(button.action.clone());
    }
}

pub fn interact(
    mut controls: Query<(&Control, &Hovered, Has<Pressed>, &mut BackgroundColor)>,
    mut panels: Query<(&Side, &mut ScrollPosition)>,
    window: Single<&Window>,
    wheel: Res<AccumulatedMouseScroll>,
) {
    for (button, hover, pressed, mut bg) in &mut controls {
        bg.0 = if pressed {
            ACTIVE
        } else if hover.get() {
            if button.base == MINT {
                Color::WHITE
            } else {
                HOVER
            }
        } else {
            button.base
        };
    }
    if let Some(pos) = window.cursor_position()
        && wheel.delta.y != 0.
    {
        for (side, mut scroll) in &mut panels {
            if if side.0 {
                pos.x < LEFT
            } else {
                pos.x > window.width() - RIGHT
            } {
                scroll.0.y = (scroll.0.y - wheel.delta.y * 32.).max(0.);
            }
        }
    }
}
