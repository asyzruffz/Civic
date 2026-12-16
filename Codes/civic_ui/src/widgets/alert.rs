use crate::{INK, MUTED, UiAssets, icon, raised_shadow, text};
use bevy::prelude::*;

/// Feedback panel with an icon, title, and supporting text.
pub fn alert(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
    warning: bool,
) -> impl Bundle {
    let color = if warning {
        Color::srgb(0.976, 0.922, 0.839)
    } else {
        Color::srgb(0.902, 0.929, 0.851)
    };
    (
        Node {
            width: percent(100),
            min_height: px(55),
            padding: UiRect::all(px(10)),
            align_items: AlignItems::Center,
            column_gap: px(8),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(color),
        raised_shadow(2.0, 6.0),
        children![
            icon(assets.info.clone(), 26.0),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                children![
                    text(title, assets.semibold.clone(), 13.0, INK),
                    text(detail, assets.regular.clone(), 11.0, MUTED)
                ]
            )
        ],
    )
}
