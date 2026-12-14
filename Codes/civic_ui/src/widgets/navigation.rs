use crate::{INK, TEAL, UiAssets, WHITE, raised_shadow, text};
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

/// Interactive tab or page button. Read `NavigationSelection` on its direct parent.
pub fn navigation_item(
    assets: &UiAssets,
    label: impl Into<String>,
    index: usize,
    selected: bool,
) -> impl Bundle {
    (
        Button,
        NavigationItem(index),
        Node {
            padding: UiRect::axes(px(12), px(6)),
            border_radius: BorderRadius::MAX,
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
    text(segments.join("  /  "), assets.medium.clone(), 12.0, INK)
}

/// A compact textual process indicator; provide labels for the current workflow.
pub fn stepper(assets: &UiAssets, steps: &[&str], active: usize) -> impl Bundle {
    let value = steps
        .iter()
        .enumerate()
        .map(|(i, label)| format!("{} {}{}", i + 1, label, if i == active { " *" } else { "" }))
        .collect::<Vec<_>>()
        .join("   /   ");
    text(value, assets.medium.clone(), 11.0, INK)
}
