use crate::{INK, MUTED, TEAL, UiAssets, WHITE, raised_shadow, text};
use bevy::prelude::*;

/// Numbered process steps with connecting lines and a highlighted current step.
pub fn stepper(assets: &UiAssets, steps: &[&str], active: usize) -> impl Bundle {
    let labels: Vec<String> = steps.iter().map(|label| (*label).to_owned()).collect();
    let count = labels.len();
    let assets = assets.clone();
    (
        Node {
            width: percent(100),
            ..default()
        },
        Children::spawn(SpawnIter(labels.into_iter().enumerate().map(
            move |(index, label)| {
                let current = index == active;
                let past = index < active;
                (
                    Node {
                        flex_basis: px(0),
                        flex_grow: 1.0,
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        ..default()
                    },
                    children![
                        (
                            Node {
                                position_type: PositionType::Absolute,
                                top: px(14),
                                left: percent(50),
                                width: percent(100),
                                height: px(1),
                                ..default()
                            },
                            BackgroundColor(if index + 1 == count {
                                Color::NONE
                            } else if past {
                                TEAL
                            } else {
                                Color::srgb(0.72, 0.68, 0.62)
                            })
                        ),
                        (
                            Node {
                                width: px(29),
                                height: px(29),
                                border_radius: BorderRadius::MAX,
                                border: UiRect::all(px(1)),
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                ..default()
                            },
                            BackgroundColor(if current { TEAL } else { PAPER_STEP }),
                            BorderColor::all(if index <= active {
                                TEAL
                            } else {
                                Color::srgb(0.72, 0.68, 0.62)
                            }),
                            if current {
                                raised_shadow(2.0, 5.0)
                            } else {
                                BoxShadow::default()
                            },
                            children![text(
                                (index + 1).to_string(),
                                assets.semibold.clone(),
                                11.0,
                                if current { WHITE } else { INK }
                            )]
                        ),
                        text(
                            label,
                            assets.regular.clone(),
                            10.0,
                            if current { INK } else { MUTED }
                        )
                    ],
                )
            },
        ))),
    )
}

const PAPER_STEP: Color = Color::srgb(0.957, 0.937, 0.906);
