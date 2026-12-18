//! Independently spawnable dialogue actions. Observe Activate when used outside a dialogue.
use crate::{DialogueButtonImages, Tooltip, UiAssets};
use bevy::{
    a11y::AccessibilityNode, input_focus::tab_navigation::TabIndex, picking::hover::Hovered,
    prelude::*, ui::Pressed, ui_widgets::Button,
};

#[derive(Component)]
pub(crate) struct DialogueButton {
    label: &'static str,
    images: DialogueButtonImages,
}

pub fn continue_button(assets: &UiAssets) -> impl Bundle {
    action(&assets.dialogue.advance, "Continue", 112.)
}

pub fn skip_button(assets: &UiAssets) -> impl Bundle {
    action(&assets.dialogue.skip, "Skip dialogue", 78.)
}

fn action(images: &DialogueButtonImages, label: &'static str, width: f32) -> impl Bundle {
    (
        Button,
        DialogueButton {
            label,
            images: images.clone(),
        },
        Hovered::default(),
        TabIndex(0),
        Tooltip::new(label),
        Node {
            width: px(width),
            height: px(68),
            flex_shrink: 0.,
            ..default()
        },
        ImageNode::new(images.idle.clone()),
    )
}

pub(crate) fn sync_dialogue_buttons(
    mut buttons: Query<(
        &DialogueButton,
        &Hovered,
        Has<Pressed>,
        &mut ImageNode,
        &mut AccessibilityNode,
    )>,
) {
    for (button, hovered, pressed, mut image, mut accessibility) in &mut buttons {
        let target = if pressed {
            &button.images.pressed
        } else if hovered.get() {
            &button.images.hover
        } else {
            &button.images.idle
        };
        if image.image != *target {
            image.image = target.clone();
        }
        if accessibility.label() != Some(button.label) {
            accessibility.set_label(button.label);
        }
    }
}
