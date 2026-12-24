//! Layout primitives for gameplay screen examples.
use bevy::{input_focus::tab_navigation::TabIndex, prelude::*, text::LineBreak};
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub(super) fn row() -> Node {
    Node {
        width: percent(100),
        align_items: AlignItems::FlexStart,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(16),
        row_gap: px(12),
        ..default()
    }
}

/// Keeps neighboring panels aligned while allowing them to wrap at smaller widths.
pub(super) fn screen_row() -> Node {
    Node {
        align_items: AlignItems::Stretch,
        column_gap: px(4),
        row_gap: px(4),
        ..row()
    }
}

/// Aligns actions to the bottom edge of their panel.
pub(super) fn actions_row() -> Node {
    Node {
        align_items: AlignItems::Center,
        margin: UiRect::top(Val::Auto),
        padding: UiRect::top(px(12)),
        column_gap: px(12),
        row_gap: px(12),
        ..row()
    }
}

pub(super) fn section(assets: &UiAssets, width: f32) -> impl Bundle {
    (
        Surface::Panel.image(assets),
        Node {
            width: px(width),
            max_width: percent(100),
            flex_grow: 1.,
            flex_basis: px(width),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Stretch,
            padding: UiRect {
                top: px(44),
                bottom: px(52),
                left: px(44),
                right: px(44),
            },
            row_gap: px(12),
            ..default()
        },
    )
}

pub(super) fn heading(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    icon: Icon,
    title: &str,
) {
    parent
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: px(10),
            ..default()
        })
        .with_children(|header| {
            header.spawn(icon.image(assets, 24.));
            header.spawn(ui::text(title, assets.bold.clone(), 19., ui::INK));
        });
}

pub(super) fn text(parent: &mut ChildSpawnerCommands, assets: &UiAssets, value: &str) {
    parent.spawn((
        ui::text(value, assets.regular.clone(), 15., ui::INK),
        TextLayout::linebreak(LineBreak::WordOrCharacter),
        Node {
            width: percent(100),
            ..default()
        },
    ));
}

pub(super) fn muted(parent: &mut ChildSpawnerCommands, assets: &UiAssets, value: &str) {
    parent.spawn((
        ui::text(value, assets.medium.clone(), 13., ui::MUTED),
        TextLayout::linebreak(LineBreak::WordOrCharacter),
        Node {
            width: percent(100),
            ..default()
        },
    ));
}

pub(super) fn action(parent: &mut ChildSpawnerCommands, assets: &UiAssets, title: &str) {
    parent.spawn((
        ui::button(assets, title, ui::ButtonStyle::Secondary),
        TabIndex(0),
    ));
}

pub(super) fn primary_action(parent: &mut ChildSpawnerCommands, assets: &UiAssets, title: &str) {
    parent.spawn((
        ui::button(assets, title, ui::ButtonStyle::Primary),
        TabIndex(0),
    ));
}

pub(super) fn slot(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    icon: Icon,
    name: &str,
    detail: &str,
    equipped: bool,
) {
    parent
        .spawn(Node {
            width: px(130),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        })
        .with_children(|slot| {
            slot.spawn((
                if equipped {
                    Surface::Equipped
                } else {
                    Surface::Slot
                }
                .image(assets),
                Node {
                    width: px(104),
                    height: px(106),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ))
            .with_child(icon.image(assets, 38.));
            slot.spawn(ui::text(name, assets.semibold.clone(), 14., ui::INK));
            slot.spawn(ui::text(detail, assets.regular.clone(), 12., ui::MUTED));
        });
}
