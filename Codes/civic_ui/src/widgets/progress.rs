use crate::{UiAssets, pill_surface};
use bevy::prelude::*;

/// A progress indicator with its value clamped to 0–1.
pub fn progress(assets: &UiAssets, value: f32) -> impl Bundle {
    track(assets, normalize(value), ())
}

pub(super) fn normalize(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub(super) fn track(assets: &UiAssets, value: f32, marker: impl Bundle) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: px(12),
            padding: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            overflow: Overflow::clip(),
            ..default()
        },
        pill_surface(assets.inset_pill.clone()),
        children![(
            marker,
            Node {
                width: percent(value * 100.0),
                height: percent(100),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            pill_surface(assets.primary_pill.clone())
        )],
    )
}
