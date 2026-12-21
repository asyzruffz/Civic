//! Sample data only. These compositions exercise the individual textures and live labels.
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub(super) fn row() -> Node {
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        column_gap: px(12),
        row_gap: px(6),
        flex_wrap: FlexWrap::Wrap,
        max_width: percent(100),
        ..default()
    }
}

pub(super) fn panel(server: &AssetServer) -> impl Bundle {
    (
        Surface::Panel.image(server),
        Node {
            width: percent(100),
            max_width: px(780),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect {
                top: px(36),
                bottom: px(46),
                left: px(36),
                right: px(36),
            },
            row_gap: px(14),
            ..default()
        },
    )
}

pub(super) fn label(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    server: &AssetServer,
    icon: Icon,
    value: &str,
) {
    parent.spawn(row()).with_children(|item| {
        item.spawn(icon.image(server, 24.));
        item.spawn(ui::text(value, assets.semibold.clone(), 16., ui::INK));
    });
}
