use super::{FOOTER, Fonts, HEADER, HOVER, LEFT, PANEL, RIGHT, column, scene_assets};
use crate::document::Library;
use bevy::{
    input::mouse::{AccumulatedMouseScroll, MouseScrollUnit},
    input_focus::tab_navigation::TabGroup,
    prelude::*,
    ui::{RelativeCursorPosition, ScrollPosition},
    ui_widgets::{ControlOrientation, Scrollbar, ScrollbarThumb},
};
use civic_client::VisualCatalog;

#[derive(Component)]
pub(super) struct Chrome;

#[derive(Component)]
pub struct FileName;

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Pane {
    Hierarchy,
    Assets,
    Inspector,
}

impl Pane {
    fn scrollable(
        self,
        parent: &mut ChildSpawnerCommands,
        offset: Vec2,
        children: impl FnOnce(&mut ChildSpawnerCommands),
    ) {
        let inspector = self == Self::Inspector;
        let target = parent
            .spawn((
                self,
                ScrollPosition(offset),
                RelativeCursorPosition::default(),
                Node {
                    width: percent(100),
                    height: percent(100),
                    flex_shrink: 1.,
                    padding: if inspector {
                        UiRect::all(px(14))
                    } else {
                        UiRect {
                            right: px(16),
                            ..UiRect::all(px(8))
                        }
                    },
                    row_gap: px(if inspector { 10 } else { 3 }),
                    overflow: Overflow::scroll_y(),
                    ..column()
                },
            ))
            .with_children(children)
            .id();
        parent
            .spawn((
                Scrollbar::new(target, ControlOrientation::Vertical, 24.),
                Node {
                    position_type: PositionType::Absolute,
                    right: px(2),
                    top: px(4),
                    bottom: px(4),
                    width: px(5),
                    ..default()
                },
            ))
            .with_children(|p| {
                p.spawn((
                    ScrollbarThumb {
                        border_radius: BorderRadius::all(px(4)),
                        ..default()
                    },
                    BackgroundColor(HOVER),
                ));
            });
    }
}

#[derive(Default)]
pub(super) struct PanelState {
    revision: Option<u64>,
    active: String,
    selection: String,
    settings: bool,
}

pub(super) fn build(
    mut commands: Commands,
    lib: Res<Library>,
    (fonts, visuals): (Res<Fonts>, Res<VisualCatalog>),
    mut state: Local<PanelState>,
    old: Query<Entity, With<Chrome>>,
    scroll: Query<(&Pane, &ScrollPosition)>,
    mut search: ResMut<scene_assets::Search>,
) {
    if state.revision == Some(lib.revision) {
        return;
    }
    if visuals.is_changed() {
        *search = default();
    }
    for id in &old {
        commands.entity(id).despawn();
    }
    let offset = |pane| {
        if (pane != Pane::Assets && state.active != lib.active)
            || (pane == Pane::Inspector
                && (state.selection != lib.selected || state.settings != lib.scene_settings))
        {
            return Vec2::ZERO;
        }
        scroll
            .iter()
            .find(|(side, _)| **side == pane)
            .map(|(_, s)| s.0)
            .unwrap_or_default()
    };
    commands
        .spawn((Chrome, TabGroup::default(), Pickable::IGNORE, full_screen()))
        .with_children(|base| {
            if let Some(dialog) = &lib.dialog {
                fonts.dialog(base, dialog, &lib.folder);
                return;
            }
            let side = Node {
                position_type: PositionType::Absolute,
                top: px(HEADER),
                bottom: px(FOOTER),
                overflow: Overflow::clip(),
                row_gap: px(0),
                ..column()
            };
            base.spawn((
                Node {
                    left: px(0),
                    width: px(LEFT),
                    ..side.clone()
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|p| {
                p.spawn(Node {
                    height: percent(57),
                    ..default()
                })
                .with_children(|p| {
                    Pane::Hierarchy
                        .scrollable(p, offset(Pane::Hierarchy), |p| fonts.hierarchy(p, &lib));
                });
                fonts.search_bar(p, &search, lib.files.len());
                p.spawn(Node {
                    flex_grow: 1.,
                    flex_basis: px(0),
                    min_height: px(0),
                    ..default()
                })
                .with_children(|p| {
                    Pane::Assets.scrollable(p, offset(Pane::Assets), |p| fonts.assets(p, &lib));
                });
            });
            base.spawn((
                Node {
                    right: px(0),
                    width: px(RIGHT),
                    ..side
                },
                BackgroundColor(PANEL),
            ))
            .with_children(|p| {
                Pane::Inspector.scrollable(p, offset(Pane::Inspector), |p| {
                    if lib.scene_settings {
                        fonts.scene_settings(p, &lib);
                    } else {
                        fonts.inspector(p, &lib, &visuals);
                    }
                });
            });
        });
    *state = PanelState {
        revision: Some(lib.revision),
        active: lib.active.clone(),
        selection: lib.selected.clone(),
        settings: lib.scene_settings,
    };
}

pub(super) fn full_screen() -> Node {
    Node {
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

pub(super) fn scroll_panels(
    mut panels: Query<(&RelativeCursorPosition, &mut ScrollPosition), With<Pane>>,
    wheel: Res<AccumulatedMouseScroll>,
) {
    if wheel.delta.y == 0. {
        return;
    }
    let factor = if wheel.unit == MouseScrollUnit::Line {
        34.
    } else {
        1.
    };
    for (cursor, mut scroll) in &mut panels {
        if cursor.cursor_over() {
            scroll.0.y = (scroll.0.y - wheel.delta.y * factor).max(0.);
        }
    }
}
