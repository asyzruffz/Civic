use super::*;
use crate::{gizmo::AXIS_COLORS, inspector::Field};
use bevy::{
    input_focus::{InputFocus, tab_navigation::TabIndex},
    picking::hover::Hovered,
    text::{EditableText, TextCursorStyle},
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button, TextInput},
};
use civic_game::AssetRoot;
use std::f32::consts::FRAC_PI_4;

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

#[derive(Resource)]
pub struct Fonts(Handle<Font>, Handle<Font>);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TreeIcon {
    Folder,
    File,
    Entity,
    Link,
}

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        Self::load(world.resource(), world.resource())
    }
}

impl Fonts {
    /// A compact tree control with a dedicated disclosure target and row target.
    pub(super) fn tree_button(
        &self,
        p: &mut ChildSpawnerCommands,
        label: &str,
        action: Action,
        active: bool,
        icon: TreeIcon,
    ) {
        let base = if active { ACTIVE } else { PANEL };
        p.spawn((
            Button,
            TabIndex(0),
            Hovered::default(),
            Control { action, base },
            Node {
                height: px(25),
                min_width: px(0),
                flex_grow: 1.,
                flex_shrink: 1.,
                padding: UiRect::horizontal(px(5)),
                column_gap: px(6),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(4)),
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(base),
            BorderColor::all(Color::NONE),
        ))
        .with_children(|p| {
            {
                let folder = icon == TreeIcon::Folder;
                let entity = matches!(icon, TreeIcon::Entity | TreeIcon::Link);
                p.spawn((
                    Node {
                        width: px(if entity { 9 } else { 13 }),
                        height: px(if entity { 9 } else { 11 }),
                        flex_shrink: 0.,
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(if folder { 2 } else { 1 })),
                        ..default()
                    },
                    BorderColor::all(MUTED),
                    UiTransform::from_rotation(Rot2::radians(if icon == TreeIcon::Link {
                        FRAC_PI_4
                    } else {
                        0.
                    })),
                    Pickable::IGNORE,
                ))
                .with_children(|p| {
                    if folder {
                        p.spawn((
                            Node {
                                position_type: PositionType::Absolute,
                                width: px(6),
                                height: px(3),
                                left: px(0),
                                top: px(-3),
                                border: UiRect {
                                    left: px(1),
                                    top: px(1),
                                    right: px(1),
                                    ..default()
                                },
                                ..default()
                            },
                            BorderColor::all(MUTED),
                            Pickable::IGNORE,
                        ));
                    }
                });
            }
            self.label(p, label, 13., if active { MINT } else { TEXT });
        });
    }

    pub(super) fn disclosure(&self, p: &mut ChildSpawnerCommands, action: Action, expanded: bool) {
        let base = PANEL;
        p.spawn((
            Button,
            TabIndex(0),
            Hovered::default(),
            Control { action, base },
            Node {
                width: px(18),
                height: px(25),
                flex_shrink: 0.,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(4)),
                ..default()
            },
            BackgroundColor(base),
        ))
        .with_children(|p| {
            p.spawn((
                Node {
                    width: px(7),
                    height: px(7),
                    border: UiRect {
                        right: px(1.5),
                        bottom: px(1.5),
                        ..default()
                    },
                    ..default()
                },
                BorderColor::all(MUTED),
                UiTransform::from_rotation(Rot2::radians(if expanded {
                    FRAC_PI_4
                } else {
                    -FRAC_PI_4
                })),
                Pickable::IGNORE,
            ));
        });
    }

    pub fn load(assets: &AssetServer, root: &AssetRoot) -> Self {
        use bevy::feathers::constants::fonts;
        let manifest = root.manifest().ok();
        let font = |key: &str, fallback: &'static str| {
            if let Some(relative) = manifest.as_ref().and_then(|m| m.relative(key).ok())
                && root.path().join(relative).is_file()
            {
                assets.load(root.asset_path(relative))
            } else {
                assets.load(fallback)
            }
        };
        Self(
            font("font.regular", fonts::REGULAR),
            font("font.semibold", fonts::BOLD),
        )
    }
}

pub(super) fn row() -> Node {
    Node {
        align_items: AlignItems::Center,
        column_gap: px(6),
        flex_shrink: 0.,
        ..default()
    }
}

pub(super) fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(8),
        flex_shrink: 0.,
        ..default()
    }
}

pub(super) fn gap(parent: &mut ChildSpawnerCommands) {
    parent.spawn(Node {
        flex_grow: 1.,
        ..default()
    });
}

pub(super) fn rule(parent: &mut ChildSpawnerCommands) {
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
    pub(super) fn font(&self, size: f32, bold: bool) -> TextFont {
        TextFont {
            font: if bold { self.1.clone() } else { self.0.clone() }.into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }

    pub(super) fn section(&self, p: &mut ChildSpawnerCommands, title: &str) {
        p.spawn(row()).with_children(|p| {
            p.spawn((
                Node {
                    width: px(3),
                    height: px(15),
                    border_radius: BorderRadius::all(px(2)),
                    ..default()
                },
                BackgroundColor(MINT),
            ));
            self.label(p, title, 15., TEXT);
        });
    }

    pub(super) fn label(
        &self,
        p: &mut ChildSpawnerCommands,
        s: impl Into<String>,
        size: f32,
        color: Color,
    ) {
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

    pub(super) fn button(
        &self,
        p: &mut ChildSpawnerCommands,
        s: impl Into<String>,
        action: Action,
        active: bool,
    ) {
        let primary = matches!(action, Action::Save | Action::Apply);
        let list = matches!(
            action,
            Action::Select(_) | Action::Open(_) | Action::Browse(_)
        );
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
            TabIndex(0),
            Hovered::default(),
            Control { action, base },
            Node {
                height: px(if list { 27 } else { 29 }),
                min_width: px(25),
                flex_shrink: if list { 1. } else { 0. },
                flex_grow: if list { 1. } else { 0. },
                padding: UiRect::horizontal(px(8)),
                border: UiRect::all(px(1)),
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
            BorderColor::all(Color::NONE),
        ));
        if !enabled {
            e.insert(InteractionDisabled);
        }
        e.with_children(|p| {
            self.label(
                p,
                s,
                12.5,
                if enabled {
                    color
                } else {
                    Color::srgb_u8(114, 126, 143)
                },
            )
        });
    }

    pub(super) fn field(
        &self,
        p: &mut ChildSpawnerCommands,
        name: &str,
        field: Field,
        value: impl ToString,
    ) {
        let value = value.to_string();
        p.spawn(row()).with_children(|p| {
            p.spawn(Node {
                width: px(88),
                ..row()
            })
            .with_children(|p| self.label(p, name, 13., MUTED));
            self.input(p, field, value, 184.);
        });
    }

    pub(super) fn input(
        &self,
        p: &mut ChildSpawnerCommands,
        field: Field,
        value: String,
        width: f32,
    ) {
        p.spawn((
            Input {
                field,
                initial: value.clone(),
            },
            self.textbox(value, width),
        ));
    }

    pub(super) fn textbox(&self, value: String, width: f32) -> impl Bundle {
        (
            TextInput,
            EditableText::new(value),
            TextLayout::no_wrap(),
            TextCursorStyle::default(),
            TabIndex(0),
            self.font(if width < 80. { 12. } else { 13. }, false),
            TextColor(TEXT),
            BackgroundColor(BAR),
            BorderColor::all(SURFACE),
            Node {
                width: px(width),
                border: UiRect::all(px(1)),
                height: px(32),
                padding: UiRect::new(px(7), px(7), px(6), px(2)),
                border_radius: BorderRadius::all(px(4)),
                align_items: AlignItems::Center,
                overflow: Overflow::clip(),
                ..default()
            },
        )
    }

    pub(super) fn vector(
        &self,
        p: &mut ChildSpawnerCommands,
        name: &str,
        field: fn(usize) -> Field,
        v: Vec3,
    ) {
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
                self.input(p, field(i), text, 73.);
            }
        });
    }
}

pub(super) fn activate(
    event: On<Activate>,
    controls: Query<&Control>,
    mut actions: MessageWriter<Action>,
) {
    if let Ok(button) = controls.get(event.event_target()) {
        actions.write(button.action.clone());
    }
}

type Focusable = Or<(With<Control>, With<TextInput>)>;

pub(super) fn interact(
    focus: Res<InputFocus>,
    mut buttons: Query<
        (&Control, &Hovered, Has<Pressed>, &mut BackgroundColor),
        Without<InteractionDisabled>,
    >,
    mut borders: Query<(Entity, Has<TextInput>, &mut BorderColor), Focusable>,
) {
    for (button, hover, pressed, mut bg) in &mut buttons {
        let color = match (pressed, hover.get(), button.base == MINT) {
            (true, _, true) => MUTED,
            (true, _, _) => ACTIVE,
            (_, true, true) => Color::WHITE,
            (_, true, _) => HOVER,
            _ => button.base,
        };
        bg.set_if_neq(BackgroundColor(color));
    }
    for (entity, input, mut border) in &mut borders {
        let color = if focus.get() == Some(entity) {
            MINT
        } else if input {
            SURFACE
        } else {
            Color::NONE
        };
        border.set_if_neq(BorderColor::all(color));
    }
}
