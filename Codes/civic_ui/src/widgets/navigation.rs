use crate::{INK, MUTED, TEAL, UiAssets, WHITE, raised_shadow, surface, text};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

/// Shared selection for tab and pagination groups; children use `navigation_item`.
#[derive(Component)]
pub struct NavigationSelection(pub usize);

#[derive(Component)]
pub struct NavigationItem(pub usize);

pub fn navigation_group(selected: usize) -> impl Bundle {
    (
        NavigationSelection(selected),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(4),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )
}

/// Raised container for a set of tabs.
pub fn tabs_group(_assets: &UiAssets, selected: usize) -> impl Bundle {
    (
        NavigationSelection(selected),
        Node {
            align_items: AlignItems::Center,
            align_self: AlignSelf::FlexStart,
            padding: UiRect::all(px(3)),
            column_gap: px(2),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BackgroundColor(Color::srgb(0.961, 0.937, 0.898)),
        raised_shadow(2.0, 6.0),
    )
}

/// Interactive tab or page button. Read `NavigationSelection` on its direct parent.
pub fn navigation_item(
    assets: &UiAssets,
    label: impl Into<String>,
    index: usize,
    selected: bool,
) -> impl Bundle {
    selectable_item(assets, label.into(), index, selected, false)
}

/// A numbered pagination item for a `navigation_group`.
pub fn pagination_item(
    assets: &UiAssets,
    label: impl Into<String>,
    index: usize,
    selected: bool,
) -> impl Bundle {
    selectable_item(assets, label.into(), index, selected, true)
}

fn selectable_item(
    assets: &UiAssets,
    label: String,
    index: usize,
    selected: bool,
    page: bool,
) -> impl Bundle {
    (
        Button,
        NavigationItem(index),
        Node {
            width: if page { px(30) } else { Val::Auto },
            height: if page { px(30) } else { Val::Auto },
            padding: if page {
                UiRect::ZERO
            } else {
                UiRect::axes(px(12), px(6))
            },
            border_radius: if page {
                BorderRadius::all(px(6))
            } else {
                BorderRadius::MAX
            },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(if selected { TEAL } else { Color::NONE }),
        if selected {
            raised_shadow(2.0, 5.0)
        } else {
            BoxShadow::default()
        },
        observe(
            |event: On<Activate>,
             parents: Query<&ChildOf>,
             items: Query<&NavigationItem>,
             mut groups: Query<&mut NavigationSelection>| {
                if let (Ok(parent), Ok(item)) = (parents.get(event.entity), items.get(event.entity))
                {
                    if let Ok(mut selected) = groups.get_mut(parent.parent()) {
                        selected.0 = item.0;
                    }
                }
            },
        ),
        children![text(
            label,
            assets.medium.clone(),
            12.0,
            if selected { WHITE } else { INK }
        )],
    )
}

/// Previous/next action for a pagination group; selection is clamped to its page count.
pub fn pagination_step(
    assets: &UiAssets,
    label: impl Into<String>,
    delta: isize,
    pages: usize,
) -> impl Bundle {
    (
        Button,
        Node {
            padding: UiRect::axes(px(6), px(6)),
            ..default()
        },
        observe(
            move |event: On<Activate>,
                  parents: Query<&ChildOf>,
                  mut groups: Query<&mut NavigationSelection>| {
                if pages > 0
                    && let Ok(parent) = parents.get(event.entity)
                    && let Ok(mut selection) = groups.get_mut(parent.parent())
                {
                    selection.0 = selection.0.saturating_add_signed(delta).min(pages - 1);
                }
            },
        ),
        children![text(label, assets.medium.clone(), 11.0, INK)],
    )
}

pub(crate) fn sync_navigation(
    groups: Query<(&NavigationSelection, &Children), Changed<NavigationSelection>>,
    items: Query<(&NavigationItem, &Children)>,
    mut backgrounds: Query<(&mut BackgroundColor, &mut BoxShadow)>,
    mut colors: Query<&mut TextColor>,
) {
    for (selection, children) in &groups {
        for child in children.iter() {
            if let Ok((item, labels)) = items.get(child) {
                let active = item.0 == selection.0;
                if let Ok((mut background, mut shadow)) = backgrounds.get_mut(child) {
                    background.0 = if active { TEAL } else { Color::NONE };
                    *shadow = if active {
                        raised_shadow(2.0, 5.0)
                    } else {
                        BoxShadow::default()
                    };
                }
                for label in labels.iter() {
                    if let Ok(mut color) = colors.get_mut(label) {
                        color.0 = if active { WHITE } else { INK };
                    }
                }
            }
        }
    }
}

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
