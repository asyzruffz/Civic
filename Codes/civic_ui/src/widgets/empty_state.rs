use crate::{INK, MUTED, UiAssets, icon, text};
use bevy::prelude::*;

pub fn empty_state(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    (
        Node {
            width: percent(100),
            align_items: AlignItems::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            padding: UiRect::all(px(8)),
            ..default()
        },
        children![
            icon(assets.search.clone(), 36.0),
            text(title, assets.semibold.clone(), 14.0, INK),
            text(detail, assets.regular.clone(), 11.0, MUTED)
        ],
    )
}
