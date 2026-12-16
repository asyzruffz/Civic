use crate::{INK, TEAL, UiAssets, WHITE, raised_shadow, text};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

/// Shared selection for tab and pagination groups; children use `navigation_item`.
#[derive(Component)]
pub struct GroupSelection(pub usize);

#[derive(Component)]
pub struct SelectionItem(pub usize);

pub(crate) fn selectable_item(
    assets: &UiAssets,
    label: String,
    index: usize,
    selected: bool,
    page: bool,
) -> impl Bundle {
    (
        Button,
        SelectionItem(index),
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
             items: Query<&SelectionItem>,
             mut groups: Query<&mut GroupSelection>| {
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
