use crate::{INK, MUTED, UiAssets, WHITE, icon, pill_surface, raised_shadow, surface, text};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    text::{EditableText, TextCursorStyle},
    ui::Pressed,
    ui_widgets::{Activate, Button, TextInput, observe},
};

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
        children![text(label, assets.semibold.clone(), 14.0, color)],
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

pub(crate) fn update_buttons(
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

/// Boolean state of a checkbox. Read this component to use the selected value.
#[derive(Component)]
pub struct Checked(pub bool);

#[derive(Component)]
pub(crate) struct CheckMark;

/// A labeled checkbox with mouse and keyboard activation supplied by Bevy widgets.
pub fn checkbox(assets: &UiAssets, label: impl Into<String>, checked: bool) -> impl Bundle {
    (
        Button,
        Checked(checked),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            min_height: px(30),
            ..default()
        },
        observe(|event: On<Activate>, mut checks: Query<&mut Checked>| {
            if let Ok(mut checked) = checks.get_mut(event.entity) {
                checked.0 = !checked.0;
            }
        }),
        children![
            (
                CheckMark,
                Node {
                    width: px(20),
                    height: px(20),
                    border_radius: BorderRadius::all(px(5)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                surface(
                    if checked {
                        assets.primary.clone()
                    } else {
                        assets.inset.clone()
                    },
                    20.0
                ),
                if checked {
                    raised_shadow(2.0, 4.0)
                } else {
                    BoxShadow::default()
                },
                children![(
                    icon(assets.check.clone(), 19.0),
                    if checked {
                        Visibility::Inherited
                    } else {
                        Visibility::Hidden
                    }
                )]
            ),
            text(label, assets.regular.clone(), 14.0, INK)
        ],
    )
}

pub(crate) fn update_checks(
    assets: Option<Res<UiAssets>>,
    checks: Query<(&Checked, &Children), Changed<Checked>>,
    mut marks: Query<(&mut ImageNode, &mut BoxShadow, &Children), With<CheckMark>>,
    mut visibility: Query<&mut Visibility>,
) {
    let Some(assets) = assets else { return };
    for (checked, children) in &checks {
        for child in children.iter() {
            if let Ok((mut image, mut shadow, descendants)) = marks.get_mut(child) {
                image.image = if checked.0 {
                    assets.primary.clone()
                } else {
                    assets.inset.clone()
                };
                *shadow = if checked.0 {
                    raised_shadow(2.0, 4.0)
                } else {
                    BoxShadow::default()
                };
                for descendant in descendants.iter() {
                    if let Ok(mut visible) = visibility.get_mut(descendant) {
                        *visible = if checked.0 {
                            Visibility::Inherited
                        } else {
                            Visibility::Hidden
                        };
                    }
                }
            }
        }
    }
}

/// Compact informational pill.
pub fn badge(assets: &UiAssets, label: impl Into<String>, color: Color) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(10), px(4)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(color),
        raised_shadow(2.0, 5.0),
        children![text(label, assets.semibold.clone(), 11.0, WHITE)],
    )
}

/// A progress indicator with its value clamped to 0–1.
pub fn progress(assets: &UiAssets, value: f32) -> impl Bundle {
    let value = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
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

/// A non-editable field surface for displaying a value or placeholder.
/// Use an editable widget when collecting input.
pub fn field_display(assets: &UiAssets, value: impl Into<String>) -> impl Bundle {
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
        children![text(value, assets.regular.clone(), 14.0, MUTED)],
    )
}

/// Single-line editable field. Add `TabIndex` and a semantic label in the host UI.
/// Read its `EditableText` component to retrieve the current value.
pub fn text_input(assets: &UiAssets, initial: &str) -> impl Bundle {
    (
        TextInput,
        EditableText::new(initial),
        TextLayout::no_wrap(),
        TextFont {
            font: assets.regular.clone().into(),
            font_size: FontSize::Px(14.0),
            ..default()
        },
        TextColor(INK),
        TextCursorStyle::default(),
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

/// Feedback panel with an icon, title, and supporting text.
pub fn alert(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
    warning: bool,
) -> impl Bundle {
    let color = if warning {
        Color::srgb(0.976, 0.922, 0.839)
    } else {
        Color::srgb(0.902, 0.929, 0.851)
    };
    (
        Node {
            width: percent(100),
            min_height: px(55),
            padding: UiRect::all(px(10)),
            align_items: AlignItems::Center,
            column_gap: px(8),
            border_radius: BorderRadius::all(px(10)),
            ..default()
        },
        BackgroundColor(color),
        raised_shadow(2.0, 6.0),
        children![
            icon(assets.info.clone(), 26.0),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    ..default()
                },
                children![
                    text(title, assets.semibold.clone(), 13.0, INK),
                    text(detail, assets.regular.clone(), 11.0, MUTED)
                ]
            )
        ],
    )
}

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
