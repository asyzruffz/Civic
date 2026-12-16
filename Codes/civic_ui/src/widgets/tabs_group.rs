use crate::{GroupSelection, UiAssets, raised_shadow};
use bevy::prelude::*;

/// Raised container for a set of tabs.
pub fn tabs_group(_assets: &UiAssets, selected: usize) -> impl Bundle {
    (
        GroupSelection(selected),
        Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::FlexStart,
            padding: UiRect::all(px(3)),
            column_gap: px(2),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgb(0.961, 0.937, 0.898)),
        raised_shadow(2.0, 6.0),
    )
}
