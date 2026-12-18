use super::systems::{label, panel, row};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(panel(server)).with_children(|kit| {
        label(kit, assets, server, Icon::Inventory, "Performance loadout");
        kit.spawn(row()).with_children(|slots| {
            for (icon, name, equipped) in [
                (Icon::Microphone, "Recording kit", true),
                (Icon::Tools, "Utility kit", false),
                (Icon::Supplies, "Supplies", false),
            ] {
                slots
                    .spawn(Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        width: px(148),
                        ..default()
                    })
                    .with_children(|slot| {
                        let frame = if equipped {
                            Surface::Equipped
                        } else {
                            Surface::Slot
                        };
                        slot.spawn((
                            frame.image(server),
                            Node {
                                width: px(104),
                                height: px(106),
                                ..row()
                            },
                        ))
                        .with_children(|item| {
                            item.spawn(icon.image(server, 40.));
                            if matches!(icon, Icon::Supplies) {
                                item.spawn((
                                    Surface::Counter.image(server),
                                    Node {
                                        position_type: PositionType::Absolute,
                                        right: px(-8),
                                        bottom: px(-2),
                                        width: px(56),
                                        height: px(30),
                                        ..row()
                                    },
                                ))
                                .with_child(ui::text(
                                    "×3",
                                    assets.bold.clone(),
                                    13.,
                                    ui::WHITE,
                                ));
                            }
                        });
                        slot.spawn(ui::text(name, assets.medium.clone(), 14., ui::INK));
                    });
            }
        });
        label(
            kit,
            assets,
            server,
            Icon::Effect,
            "Rehearsed for the next set",
        );
    });
    parent.spawn(row()).with_children(|path| {
        for (icon, name) in [
            (Icon::Student, "Student"),
            (Icon::Musician, "Musician"),
            (Icon::Actor, "Actor"),
        ] {
            path.spawn(Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|step| {
                step.spawn((
                    Surface::Career.image(server),
                    Node {
                        width: px(88),
                        height: px(90),
                        ..row()
                    },
                ))
                .with_child(icon.image(server, 34.));
                step.spawn(ui::text(name, assets.semibold.clone(), 14., ui::INK));
            });
            if name != "Actor" {
                path.spawn((
                    ImageNode {
                        image: assets.chevron_right_light.clone(),
                        color: ui::TEAL,
                        ..default()
                    },
                    Node {
                        width: px(20),
                        height: px(20),
                        margin: UiRect::bottom(px(20)),
                        ..default()
                    },
                ));
            }
        }
    });
}
