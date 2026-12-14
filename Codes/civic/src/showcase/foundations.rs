use super::{heading, row};
use bevy::prelude::*;
use civic_ui::{self as ui, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::panel(assets)).with_children(|p| {
        heading(
            p,
            assets,
            "Foundations",
            "Warm surfaces, soft depth and a calm green accent",
        );
        p.spawn(row()).with_children(|r| {
            for (name, color) in [
                ("Base", ui::PAPER),
                ("Raised", ui::WHITE),
                ("Inset", Color::srgb(0.91, 0.88, 0.83)),
                ("Pressed", Color::srgb(0.84, 0.80, 0.74)),
            ] {
                r.spawn(Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|tile| {
                    tile.spawn((
                        Node {
                            width: percent(100),
                            height: px(43),
                            border_radius: BorderRadius::all(px(10)),
                            border: UiRect::all(px(1)),
                            ..default()
                        },
                        BackgroundColor(color),
                        BorderColor::all(Color::srgb(0.84, 0.81, 0.76)),
                    ));
                    tile.spawn(ui::text(name, assets.medium.clone(), 10.0, ui::MUTED));
                });
            }
        });
        p.spawn(row()).with_children(|r| {
            for color in [
                ui::TEAL,
                Color::srgb(0.54, 0.68, 0.59),
                Color::srgb(0.80, 0.84, 0.72),
                Color::srgb(0.97, 0.88, 0.77),
                Color::srgb(0.96, 0.80, 0.74),
            ] {
                r.spawn((
                    Node {
                        width: px(24),
                        height: px(24),
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    BackgroundColor(color),
                ));
            }
            r.spawn(ui::text(
                "  Inter · 4 / 8 / 12 / 16 / 24 px",
                assets.medium.clone(),
                11.0,
                ui::MUTED,
            ));
        });
    });
}
