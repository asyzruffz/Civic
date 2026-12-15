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
            for (name, image, raised) in [
                ("Base", assets.base.clone(), false),
                ("Raised", assets.raised.clone(), true),
                ("Inset", assets.inset.clone(), false),
                ("Pressed", assets.pressed.clone(), false),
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
                            ..default()
                        },
                        ui::surface(image, 20.0),
                        if raised {
                            ui::raised_shadow(4.0, 8.0)
                        } else {
                            BoxShadow::default()
                        },
                    ));
                    tile.spawn(ui::text(name, assets.medium.clone(), 10.0, ui::MUTED));
                });
            }
        });
        p.spawn(ui::text(
            "ELEVATION",
            assets.semibold.clone(),
            10.0,
            ui::MUTED,
        ));
        p.spawn(row()).with_children(|r| {
            for (label, level) in [
                ("1 Flat", ui::Elevation::Flat),
                ("2 Hover", ui::Elevation::Hover),
                ("3 Raised", ui::Elevation::Raised),
                ("4 Modal", ui::Elevation::Modal),
                ("5 Popover", ui::Elevation::Popover),
            ] {
                r.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        height: px(32),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    ui::surface(assets.raised.clone(), 20.0),
                    ui::elevation_shadow(level),
                    children![ui::text(label, assets.medium.clone(), 9.0, ui::INK)],
                ));
            }
        });
        p.spawn(ui::text(
            "TYPOGRAPHY",
            assets.semibold.clone(),
            10.0,
            ui::MUTED,
        ));
        p.spawn(row()).with_children(|r| {
            r.spawn(ui::text("H1 32", assets.bold.clone(), 32.0, ui::INK));
            r.spawn(ui::text("H2 24", assets.semibold.clone(), 24.0, ui::INK));
            r.spawn(ui::text("Body 16", assets.regular.clone(), 16.0, ui::MUTED));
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
            r.spawn((
                ui::text("Inter ", assets.medium.clone(), 11.0, ui::MUTED),
                children![
                    size_span(assets, "4", 4.0),
                    size_span(assets, "  ", 11.0),
                    size_span(assets, "8", 8.0),
                    size_span(assets, "  ", 11.0),
                    size_span(assets, "12", 12.0),
                    size_span(assets, "  ", 11.0),
                    size_span(assets, "16", 16.0),
                    size_span(assets, "  ", 11.0),
                    size_span(assets, "24", 24.0),
                    size_span(assets, " px", 11.0),
                ],
            ));
        });
    });
}

fn size_span(assets: &UiAssets, value: &'static str, size: f32) -> impl Bundle {
    (
        TextSpan::new(value),
        TextFont {
            font: assets.medium.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(ui::MUTED),
    )
}
