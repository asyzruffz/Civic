use crate::{INK, TEAL, UiAssets, raised_shadow, text};
use bevy::prelude::*;

/// Initials avatar for use when no portrait image is available.
pub fn avatar(assets: &UiAssets, initials: impl Into<String>) -> impl Bundle {
    (
        Node {
            width: px(32),
            height: px(32),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.84, 0.89, 0.83)),
        BorderColor::all(TEAL),
        raised_shadow(2.0, 5.0),
        children![text(initials, assets.semibold.clone(), 11.0, INK)],
    )
}
