use crate::{
    GroupSelection, INK, SelectionItem, TEAL, UiAssets, WHITE, raised_shadow, selectable_item,
};
use bevy::prelude::*;

pub fn navigation_group(selected: usize) -> impl Bundle {
    (
        GroupSelection(selected),
        Node {
            align_items: AlignItems::Center,
            column_gap: px(4),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        },
    )
}

/// Interactive tab or page button. Read `GroupSelection` on its direct parent.
pub fn navigation_item(
    assets: &UiAssets,
    label: impl Into<String>,
    index: usize,
    selected: bool,
) -> impl Bundle {
    selectable_item(assets, label.into(), index, selected, false)
}

pub(crate) fn sync_navigation(
    groups: Query<(&GroupSelection, &Children), Changed<GroupSelection>>,
    items: Query<(&SelectionItem, &Children)>,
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
