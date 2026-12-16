use crate::{GroupSelection, INK, UiAssets, selectable_item, text};
use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button, observe},
};

/// A numbered pagination item for a `navigation_group`.
pub fn pagination_item(
    assets: &UiAssets,
    label: impl Into<String>,
    index: usize,
    selected: bool,
) -> impl Bundle {
    selectable_item(assets, label.into(), index, selected, true)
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
                  mut groups: Query<&mut GroupSelection>| {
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
