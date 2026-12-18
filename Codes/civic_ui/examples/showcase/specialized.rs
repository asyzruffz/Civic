//! Page two of the component showcase.
mod community;
mod conversation;
mod district;
mod loadout;
mod systems;

use bevy::{input_focus::tab_navigation::TabIndex, prelude::*};
use civic_ui::{self as ui, GroupSelection, UiAssets};

#[derive(Component)]
pub(crate) struct GalleryTabs;

#[derive(Component)]
pub(crate) struct GalleryView(usize);

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(ui::text("Game UI", assets.bold.clone(), 30., ui::INK));
    let tabs = [
        "Dialogue",
        "Loadout & careers",
        "District & jobs",
        "Community",
    ];
    parent
        .spawn((
            GroupSelection(0),
            GalleryTabs,
            Node {
                width: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(4),
                row_gap: px(6),
                ..default()
            },
        ))
        .with_children(|group| {
            for (index, title) in tabs.into_iter().enumerate() {
                group.spawn((
                    ui::navigation_item(assets, title, index, index == 0),
                    TabIndex(0),
                ));
            }
        });
    for index in 0..tabs.len() {
        parent
            .spawn((
                GalleryView(index),
                Node {
                    width: percent(100),
                    max_width: px(980),
                    min_height: px(484),
                    display: if index == 0 {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(12),
                    ..default()
                },
            ))
            .with_children(|view| match index {
                0 => conversation::spawn(view, assets),
                1 => loadout::spawn(view, assets, server),
                2 => district::spawn(view, assets, server),
                _ => community::spawn(view, assets, server),
            });
    }
}

pub fn sync_gallery(
    tabs: Query<&GroupSelection, (With<GalleryTabs>, Changed<GroupSelection>)>,
    mut views: Query<(&GalleryView, &mut Node)>,
) {
    if let Ok(selected) = tabs.single() {
        for (view, mut node) in &mut views {
            node.display = if view.0 == selected.0 {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
}
