use crate::{Checked, INK, TEAL, UiAssets, WHITE, knob_shadow, raised_shadow, surface, text};
use bevy::{
    prelude::*,
    ui::Checked as RadioChecked,
    ui_widgets::{
        Activate, Button, RadioButton, RadioGroup, Slider, SliderRange, SliderThumb, SliderValue,
        TrackClick, observe, radio_self_update, slider_self_update,
    },
};

#[derive(Component)]
pub(crate) struct SwitchTrack;

/// An independently toggleable switch. Read or update its `Checked` component.
pub fn switch(assets: &UiAssets, label: impl Into<String>, checked: bool) -> impl Bundle {
    (
        Button,
        Checked(checked),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(8),
            min_height: px(30),
            ..default()
        },
        observe(|event: On<Activate>, mut values: Query<&mut Checked>| {
            if let Ok(mut value) = values.get_mut(event.entity) {
                value.0 = !value.0;
            }
        }),
        children![
            (
                SwitchTrack,
                Node {
                    width: px(44),
                    height: px(24),
                    padding: UiRect::all(px(3)),
                    border_radius: BorderRadius::MAX,
                    justify_content: if checked {
                        JustifyContent::FlexEnd
                    } else {
                        JustifyContent::FlexStart
                    },
                    ..default()
                },
                BackgroundColor(if checked {
                    TEAL
                } else {
                    Color::srgb(0.78, 0.75, 0.70)
                }),
                BoxShadow::new(
                    Color::srgba(0.30, 0.25, 0.20, 0.25),
                    px(1),
                    px(1),
                    px(0),
                    px(4)
                ),
                children![(
                    Node {
                        width: px(18),
                        height: px(18),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(WHITE),
                    knob_shadow()
                )]
            ),
            text(label, assets.regular.clone(), 13.0, INK)
        ],
    )
}

#[derive(Component)]
pub(crate) struct RadioDot;

#[derive(Component)]
pub(crate) struct InitialRadio(bool);

/// A radio group. Children must be `radio_option` bundles; selected options carry Bevy's `ui::Checked`.
pub fn radio_group() -> impl Bundle {
    (
        RadioGroup,
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(12),
            row_gap: px(4),
            ..default()
        },
        observe(radio_self_update),
    )
}

pub fn radio_option(assets: &UiAssets, label: impl Into<String>, selected: bool) -> impl Bundle {
    (
        RadioButton,
        Node {
            align_items: AlignItems::Center,
            column_gap: px(6),
            min_height: px(26),
            ..default()
        },
        children![
            (
                Node {
                    width: px(18),
                    height: px(18),
                    border: UiRect::all(px(2)),
                    border_radius: BorderRadius::MAX,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(WHITE),
                BorderColor::all(TEAL),
                raised_shadow(1.0, 3.0),
                children![(
                    RadioDot,
                    Node {
                        width: px(8),
                        height: px(8),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(if selected { TEAL } else { Color::NONE })
                )]
            ),
            text(label, assets.regular.clone(), 13.0, INK)
        ],
        InitialRadio(selected),
    )
}

#[derive(Component)]
pub(crate) struct SliderFill;

#[derive(Component)]
pub(crate) struct SliderKnob;

/// Slider with a normalized value in the inclusive range 0–1.
/// Read or write Bevy's `SliderValue`; pointer and keyboard interaction update it automatically.
pub fn slider(assets: &UiAssets, value: f32) -> impl Bundle {
    let value = if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (
        Slider {
            track_click: TrackClick::Snap,
            ..default()
        },
        SliderRange::new(0.0, 1.0),
        SliderValue(value),
        observe(slider_self_update),
        Node {
            width: percent(100),
            height: px(28),
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            (
                Node {
                    width: percent(100),
                    height: px(6),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                surface(assets.inset.clone(), 16.0),
                children![(
                    SliderFill,
                    Node {
                        width: percent(value * 100.0),
                        height: percent(100),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(TEAL)
                )]
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(20),
                    height: px(20),
                    ..default()
                },
                children![(
                    SliderThumb,
                    SliderKnob,
                    Node {
                        width: px(20),
                        height: px(20),
                        position_type: PositionType::Absolute,
                        left: percent(value * 100.0),
                        border_radius: BorderRadius::MAX,
                        border: UiRect::all(px(1)),
                        ..default()
                    },
                    BackgroundColor(WHITE),
                    BorderColor::all(Color::srgb(0.77, 0.74, 0.69)),
                    knob_shadow()
                )]
            )
        ],
    )
}

pub(crate) fn sync_widgets(
    mut commands: Commands,
    initial_radios: Query<(Entity, &InitialRadio), Added<InitialRadio>>,
    switches: Query<(&Checked, &Children), Changed<Checked>>,
    mut tracks: Query<
        (&mut Node, &mut BackgroundColor),
        (With<SwitchTrack>, Without<SliderFill>, Without<SliderKnob>),
    >,
    radios: Query<(Entity, Has<RadioChecked>), With<RadioButton>>,
    sliders: Query<(Entity, &SliderValue, &SliderRange), Changed<SliderValue>>,
    children: Query<&Children>,
    mut dots: Query<&mut BackgroundColor, (With<RadioDot>, Without<SwitchTrack>)>,
    mut slider_parts: Query<
        (&mut Node, Has<SliderFill>, Has<SliderKnob>),
        (
            Without<SwitchTrack>,
            Or<(With<SliderFill>, With<SliderKnob>)>,
        ),
    >,
) {
    for (entity, selected) in &initial_radios {
        if selected.0 {
            commands.entity(entity).insert(RadioChecked);
        }
    }
    for (checked, children) in &switches {
        for child in children.iter() {
            if let Ok((mut node, mut color)) = tracks.get_mut(child) {
                node.justify_content = if checked.0 {
                    JustifyContent::FlexEnd
                } else {
                    JustifyContent::FlexStart
                };
                color.0 = if checked.0 {
                    TEAL
                } else {
                    Color::srgb(0.78, 0.75, 0.70)
                };
            }
        }
    }
    for (radio, checked) in &radios {
        for child in children.iter_descendants(radio) {
            if let Ok(mut color) = dots.get_mut(child) {
                color.0 = if checked { TEAL } else { Color::NONE };
            }
        }
    }
    for (slider, value, range) in &sliders {
        let position = range.thumb_position(value.0) * 100.0;
        for child in children.iter_descendants(slider) {
            if let Ok((mut node, fill, knob)) = slider_parts.get_mut(child) {
                if fill {
                    node.width = percent(position);
                }
                if knob {
                    node.left = percent(position);
                }
            }
        }
    }
}
