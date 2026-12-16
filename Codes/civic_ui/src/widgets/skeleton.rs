use bevy::prelude::*;

/// A neutral placeholder bar for a loading state.
pub fn skeleton(width_percent: f32) -> impl Bundle {
    let width = if width_percent.is_finite() {
        width_percent.clamp(0.0, 100.0)
    } else {
        0.0
    };
    (
        Node {
            width: percent(width),
            height: px(9),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgb(0.84, 0.81, 0.77)),
    )
}
