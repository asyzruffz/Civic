use crate::{UiAssets, WHITE, raised_shadow, text};
use bevy::prelude::*;

/// Compact informational pill.
pub fn badge(assets: &UiAssets, label: impl Into<String>, color: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(10), px(4)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color),
        raised_shadow(2.0, 5.0),
        children![text(label, assets.semibold.clone(), 11.0, WHITE)],
    )
}
