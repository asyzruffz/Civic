mod controls;
mod display;
mod feedback;
mod foundations;
mod navigation;
mod pagination;
mod specialized;
#[cfg(test)]
mod tests;

use bevy::{input_focus::tab_navigation::TabGroup, prelude::*, ui_widgets::ScrollArea};
use civic_game::AssetRoot;
use civic_ui::{self as ui, UiAssets};

pub use pagination::sync_showcase_page;

#[derive(Component)]
pub struct DemoModal;

#[derive(Component)]
pub struct DemoTable;

pub fn row() -> Node {
    Node {
        width: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(8),
        ..default()
    }
}

pub fn column() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        flex_basis: px(0),
        row_gap: px(12),
        ..default()
    }
}

pub fn heading(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    title: &str,
    description: &str,
) {
    parent.spawn(ui::text(title, assets.bold.clone(), 17.0, ui::INK));
    parent.spawn(ui::text(
        description,
        assets.regular.clone(),
        11.0,
        ui::MUTED,
    ));
}

pub fn setup(mut commands: Commands, server: Res<AssetServer>, root: Res<AssetRoot>) {
    let assets = UiAssets::load(&server, root.manifest().unwrap().entries()).unwrap();
    commands.spawn(Camera2d);
    commands.insert_resource(assets.clone());
    commands
        .spawn((
            TabGroup::default(),
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::axes(px(24), px(18)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                ..default()
            },
            BackgroundColor(ui::PAPER),
        ))
        .with_children(|root| {
            root.spawn((
                ScrollArea,
                pagination::ShowcaseViewport,
                Node {
                    width: percent(100),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    min_height: px(0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::CenterSafe,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
            ))
            .with_children(|stage| {
                stage
                    .spawn((
                        pagination::ShowcasePage(0),
                        Node {
                            width: percent(100),
                            max_width: px(1392),
                            flex_shrink: 0.0,
                            flex_direction: FlexDirection::Column,
                            row_gap: px(12),
                            ..default()
                        },
                    ))
                    .with_children(|page| {
                        page.spawn(Node {
                            width: percent(100),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        })
                        .with_children(|header| {
                            header
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: px(2),
                                    ..default()
                                })
                                .with_children(|title| {
                                    title.spawn(ui::text(
                                        "Civic UI",
                                        assets.bold.clone(),
                                        30.0,
                                        ui::INK,
                                    ));
                                    title.spawn(ui::text(
                                        "Components & style guide",
                                        assets.regular.clone(),
                                        13.0,
                                        ui::MUTED,
                                    ));
                                });
                            header.spawn(ui::badge(&assets, "DESIGN SYSTEM", ui::TEAL));
                        });
                        page.spawn(Node {
                            width: percent(100),
                            column_gap: px(14),
                            align_items: AlignItems::FlexStart,
                            ..default()
                        })
                        .with_children(|grid| {
                            grid.spawn(column()).with_children(|left| {
                                foundations::spawn(left, &assets);
                                controls::spawn(left, &assets);
                            });
                            grid.spawn(column()).with_children(|middle| {
                                navigation::spawn(middle, &assets);
                                display::spawn(middle, &assets);
                            });
                            grid.spawn(column()).with_children(|right| {
                                feedback::spawn(right, &assets);
                            });
                        });
                    });
                for index in 1..pagination::PAGE_COUNT {
                    stage
                        .spawn((
                            pagination::ShowcasePage(index),
                            Node {
                                display: Display::None,
                                width: percent(100),
                                max_width: px(1100),
                                flex_shrink: 0.0,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(18),
                                ..default()
                            },
                        ))
                        .with_children(|page| specialized::spawn(page, &assets, index));
                }
            });
            pagination::spawn_footer(root, &assets);
            root.spawn((
                ui::confirmation_modal(
                    &assets,
                    "Confirm booking?",
                    "Do you want to proceed with your reservation?",
                ),
                DemoModal,
            ));
        });
}

pub fn sync_showcase(
    modals: Query<&ui::ModalState, (With<DemoModal>, Changed<ui::ModalState>)>,
    mut status: Query<&mut Text, With<feedback::ModalStatus>>,
) {
    for modal in &modals {
        if let Some(result) = modal.result {
            for mut label in &mut status {
                **label = if result {
                    "Booking confirmed"
                } else {
                    "Booking canceled"
                }
                .into();
            }
        }
    }
}
