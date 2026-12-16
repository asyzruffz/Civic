//! The compact advance control used by character dialogue.
use bevy::{
    a11y::AccessibilityNode,
    picking::{Pickable, hover::Hovered},
    prelude::*,
    ui::Pressed,
    ui_widgets::Button,
};

use crate::{Tooltip, UiAssets, icon, pill_surface, raised_shadow};

#[derive(Component)]
pub(crate) struct Continue;

pub(super) fn continue_button(assets: &UiAssets) -> impl Bundle {
    (
        Button,
        Continue,
        Hovered::default(),
        Tooltip::new("Continue"),
        Node {
            width: px(42),
            height: px(42),
            flex_shrink: 0.0,
            border_radius: BorderRadius::MAX,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        pill_surface(assets.primary_pill.clone()),
        raised_shadow(2.0, 5.0),
        children![(
            icon(assets.chevron_right_light.clone(), 22.0),
            Pickable::IGNORE
        )],
    )
}

pub(crate) fn sync_continue(
    mut buttons: Query<
        (
            &Hovered,
            Has<Pressed>,
            &mut ImageNode,
            &mut BoxShadow,
            &mut AccessibilityNode,
        ),
        With<Continue>,
    >,
) {
    for (hovered, pressed, mut image, mut shadow, mut accessibility) in &mut buttons {
        image.color = if pressed {
            Color::srgb(0.75, 0.85, 0.82)
        } else if hovered.get() {
            Color::WHITE
        } else {
            Color::srgb(0.93, 0.96, 0.95)
        };
        *shadow = if pressed {
            BoxShadow::default()
        } else if hovered.get() {
            raised_shadow(4.0, 8.0)
        } else {
            raised_shadow(2.0, 5.0)
        };
        if accessibility.label() != Some("Continue") {
            accessibility.set_label("Continue");
        }
    }
}
