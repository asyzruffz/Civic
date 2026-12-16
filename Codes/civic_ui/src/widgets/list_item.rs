use crate::{INK, MUTED, UiAssets, text};
use bevy::prelude::*;

pub fn list_item(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    (
        Node {
            width: percent(100),
            padding: UiRect::axes(px(8), px(5)),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        },
        children![
            text(title, assets.semibold.clone(), 12.0, INK),
            text(detail, assets.regular.clone(), 11.0, MUTED)
        ],
    )
}
