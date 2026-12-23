use crate::{INK, MUTED, UiAssets, WHITE, raised_shadow, surface, text};
use bevy::{picking::hover::Hovered, prelude::*, ui::Pressed, ui_widgets::Button};

#[derive(Component, Clone, Copy)]
pub enum ButtonStyle {
    Primary,
    Secondary,
}

/// A button that emits `Activate`; attach an observer to perform an action.
pub fn button(assets: &UiAssets, label: impl Into<String>, style: ButtonStyle) -> impl Bundle {
    let (image, color) = match style {
        ButtonStyle::Primary => (assets.primary.clone(), WHITE),
        ButtonStyle::Secondary => (assets.outline.clone(), INK),
    };
    (
        Button,
        Hovered::default(),
        style,
        surface(image, 20.0),
        raised_shadow(3.0, 7.0),
        Node {
            min_width: px(145),
            height: px(40),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        children![(
            text(label, assets.semibold.clone(), 14.0, color),
            TextLayout::new(Justify::Center, LineBreak::WordOrCharacter)
        )],
    )
}

/// A non-interactive disabled button. It cannot receive focus or activate.
pub fn disabled_button(assets: &UiAssets, label: impl Into<String>) -> impl Bundle {
    (
        Node {
            min_width: px(105),
            height: px(40),
            padding: UiRect::horizontal(px(12)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgb(0.85, 0.82, 0.78)),
        children![text(label, assets.medium.clone(), 12.0, MUTED)],
    )
}

pub(crate) fn sync_buttons(
    assets: Option<Res<UiAssets>>,
    mut buttons: Query<(
        &ButtonStyle,
        &Hovered,
        Has<Pressed>,
        &mut ImageNode,
        &mut BoxShadow,
    )>,
) {
    let Some(assets) = assets else { return };
    for (style, hover, pressed, mut image, mut shadow) in &mut buttons {
        *shadow = if pressed {
            BoxShadow::default()
        } else if hover.get() {
            raised_shadow(5.0, 10.0)
        } else {
            raised_shadow(3.0, 7.0)
        };
        image.image = match style {
            ButtonStyle::Secondary if pressed => assets.pressed.clone(),
            ButtonStyle::Secondary if hover.get() => assets.secondary_hover.clone(),
            ButtonStyle::Secondary => assets.outline.clone(),
            ButtonStyle::Primary if pressed => assets.primary_pressed.clone(),
            ButtonStyle::Primary if hover.get() => assets.primary_hover.clone(),
            ButtonStyle::Primary => assets.primary.clone(),
        };
    }
}
