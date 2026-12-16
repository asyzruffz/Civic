use crate::{INK, UiAssets, raised_shadow, surface, text};
use bevy::prelude::*;

pub fn breadcrumb(assets: &UiAssets, segments: &[&str]) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(12), px(8)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        surface(assets.raised.clone(), 20.0),
        raised_shadow(2.0, 6.0),
        children![text(
            segments.join("  /  "),
            assets.medium.clone(),
            12.0,
            INK
        )],
    )
}
