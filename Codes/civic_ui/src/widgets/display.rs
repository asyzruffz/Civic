use crate::{INK, MUTED, TEAL, UiAssets, WHITE, raised_shadow, surface, text};
use bevy::prelude::*;

/// Data for a compact table. Modify this component to rebuild its rows.
#[derive(Component, Clone, Debug)]
pub struct TableData {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

pub fn table(columns: Vec<String>, rows: Vec<Vec<String>>) -> impl Bundle {
    (
        TableData { columns, rows },
        Node {
            width: percent(100),
            flex_direction: FlexDirection::Column,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(8)),
            overflow: Overflow::clip(),
            ..default()
        },
        BorderColor::all(Color::srgb(0.88, 0.85, 0.81)),
        BackgroundColor(WHITE),
        raised_shadow(3.0, 7.0),
    )
}

pub(crate) fn sync_tables(
    mut commands: Commands,
    assets: Option<Res<UiAssets>>,
    tables: Query<(Entity, &TableData), Changed<TableData>>,
) {
    let Some(assets) = assets else { return };
    for (entity, table) in &tables {
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parent| {
                parent
                    .spawn((
                        Node {
                            width: percent(100),
                            padding: UiRect::axes(px(10), px(6)),
                            column_gap: px(8),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.94, 0.92, 0.89)),
                    ))
                    .with_children(|row| {
                        for column in &table.columns {
                            row.spawn((
                                text(column.clone(), assets.semibold.clone(), 11.0, INK),
                                Node {
                                    flex_grow: 1.0,
                                    flex_basis: px(0),
                                    ..default()
                                },
                            ));
                        }
                    });
                for cells in &table.rows {
                    parent
                        .spawn(Node {
                            width: percent(100),
                            padding: UiRect::axes(px(10), px(6)),
                            column_gap: px(8),
                            border: UiRect::top(px(1)),
                            ..default()
                        })
                        .insert(BorderColor::all(Color::srgb(0.91, 0.89, 0.85)))
                        .with_children(|row| {
                            for index in 0..table.columns.len() {
                                let cell = cells.get(index).cloned().unwrap_or_default();
                                row.spawn((
                                    text(cell, assets.regular.clone(), 12.0, INK),
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: px(0),
                                        ..default()
                                    },
                                ));
                            }
                        });
                }
            });
    }
}

/// General card container; attach arbitrary content as children.
pub fn card(assets: &UiAssets) -> impl Bundle {
    (
        surface(assets.raised.clone(), 20.0),
        Node {
            width: percent(100),
            padding: UiRect::all(px(12)),
            flex_direction: FlexDirection::Column,
            row_gap: px(6),
            border_radius: BorderRadius::all(px(12)),
            ..default()
        },
        raised_shadow(4.0, 8.0),
    )
}

pub fn list_item(
    assets: &UiAssets,
    title: impl Into<String>,
    detail: impl Into<String>,
) -> impl Bundle {
    (
        Node {
            width: percent(100),
            padding: UiRect::axes(px(8), px(5)),
            flex_direction: FlexDirection::Column,
            row_gap: px(2),
            ..default()
        },
        children![
            text(title, assets.semibold.clone(), 12.0, INK),
            text(detail, assets.regular.clone(), 11.0, MUTED)
        ],
    )
}

/// Initials avatar for use when no portrait image is available.
pub fn avatar(assets: &UiAssets, initials: impl Into<String>) -> impl Bundle {
    (
        Node {
            width: px(32),
            height: px(32),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgb(0.84, 0.89, 0.83)),
        BorderColor::all(TEAL),
        raised_shadow(2.0, 5.0),
        children![text(initials, assets.semibold.clone(), 11.0, INK)],
    )
}
