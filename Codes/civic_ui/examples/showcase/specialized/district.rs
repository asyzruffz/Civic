use super::layout::{heading, muted, screen_row, section, text};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(assets, 565.)).with_children(|map| {
            heading(map, assets, Icon::Map, "Alder Market");
            muted(map, assets, "DISTRICT MAP   /   FRIDAY 14:30");
            map.spawn((
                ui::surface(assets.inset.clone(), 20.),
                Node {
                    width: percent(100),
                    height: px(250),
                    position_type: PositionType::Relative,
                    ..default()
                },
            ))
            .with_children(|area| {
                // The light streets give the location markers a spatial context.
                for (left, top, width, height) in [
                    (5., 42., 90., 12.),
                    (32., 8., 12., 84.),
                    (70., 8., 10., 40.),
                ] {
                    area.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(left),
                            top: percent(top),
                            width: percent(width),
                            height: percent(height),
                            border_radius: BorderRadius::all(px(8)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.83, 0.79, 0.72, 0.65)),
                    ));
                }
                for (icon, name, left, top) in [
                    (Icon::Named("market".into()), "Arcade", 22., 12.),
                    (Icon::Offer, "Job board", 65., 38.),
                    (Icon::Journal, "Library", 25., 62.),
                ] {
                    area.spawn(Node {
                        position_type: PositionType::Absolute,
                        left: percent(left),
                        top: percent(top),
                        align_items: AlignItems::Center,
                        flex_direction: FlexDirection::Column,
                        ..default()
                    })
                    .with_children(|point| {
                        point
                            .spawn((
                                Surface::Marker.image(assets),
                                Node {
                                    width: px(52),
                                    height: px(65),
                                    padding: UiRect::bottom(px(16)),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                            ))
                            .with_child(icon.image(assets, 20.));
                        point.spawn(ui::text(name, assets.semibold.clone(), 13., ui::INK));
                    });
                }
            });
            muted(
                map,
                assets,
                "MAP KEY: MARKET   /   OFFERS   /   PUBLIC SERVICES",
            );
        });
        screen.spawn(section(assets, 310.)).with_children(|detail| {
            heading(
                detail,
                assets,
                Icon::Named("market".into()),
                "Market arcade",
            );
            muted(detail, assets, "SELECTED LOCATION");
            text(detail, assets, "Arcade access under review.");
            text(
                detail,
                assets,
                "The vendor lane is open. The courtyard can host a smaller programme.",
            );
            heading(detail, assets, Icon::Deadline, "Next review");
            text(detail, assets, "Friday 17:00");
            muted(
                detail,
                assets,
                "World time continues while the map is open.",
            );
        });
    });
}
