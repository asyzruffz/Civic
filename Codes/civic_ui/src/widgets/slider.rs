use super::progress::{normalize, track};
use crate::{UiAssets, WHITE, raised_shadow};
use bevy::{
    prelude::*,
    ui_widgets::{
        Slider, SliderRange, SliderThumb, SliderValue, TrackClick, observe, slider_self_update,
    },
};

#[derive(Component)]
pub(crate) struct SliderFill;

#[derive(Component)]
pub(crate) struct SliderKnob;

/// Slider with a normalized value in the inclusive range 0–1.
/// Read or write Bevy's `SliderValue`; pointer and keyboard interaction update it automatically.
pub fn slider(assets: &UiAssets, value: f32) -> impl Bundle {
    let value = normalize(value);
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
            track(assets, value, SliderFill),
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
                    raised_shadow(2.0, 5.0)
                )]
            )
        ],
    )
}

pub(crate) fn sync_sliders(
    sliders: Query<(Entity, &SliderValue, &SliderRange), Changed<SliderValue>>,
    children: Query<&Children>,
    mut parts: Query<(&mut Node, Has<SliderFill>, Has<SliderKnob>)>,
) {
    for (slider, value, range) in &sliders {
        let position = range.thumb_position(value.0) * 100.0;
        for child in children.iter_descendants(slider) {
            if let Ok((mut node, fill, knob)) = parts.get_mut(child) {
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
