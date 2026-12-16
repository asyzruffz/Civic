use crate::{UiAssets, raised_shadow, surface};
use bevy::prelude::*;

/// General card container; attach arbitrary content as children.
pub fn card(assets: &UiAssets) -> impl Bundle {
    (
        surface(assets.raised.clone(), 20.0),
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        raised_shadow(4.0, 8.0),
    )
}
