use crate::{MUTED, UiAssets, surface, text};
use bevy::prelude::*;

/// A non-editable field surface for displaying a value or placeholder.
/// Use an editable widget when collecting input.
pub fn field_display(assets: &UiAssets, value: impl Into<String>) -> impl Bundle {
    (
        field_display_surface(assets),
        children![text(value, assets.regular.clone(), 14.0, MUTED)],
    )
}

/// A non-editable field frame for custom content, such as a scrolling viewport.
pub fn field_display_surface(assets: &UiAssets) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: px(40),
            padding: UiRect::axes(px(14), px(10)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        surface(assets.field.clone(), 16.0),
    )
}
