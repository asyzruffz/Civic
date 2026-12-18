use super::systems::{label, panel, row};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(panel(server)).with_children(|roster| {
        label(
            roster,
            assets,
            server,
            Icon::Company,
            "Alder Sound Cooperative",
        );
        roster.spawn(row()).with_children(|crew| {
            for (name, ready) in [("Mara", true), ("Jun", true), ("Leo", false)] {
                crew.spawn((
                    Surface::Member.image(server),
                    Node {
                        width: px(76),
                        height: px(80),
                        ..row()
                    },
                ))
                .with_children(|member| {
                    member.spawn(ui::text(name, assets.bold.clone(), 15., ui::INK));
                    if ready {
                        member.spawn((
                            Surface::Ready.image(server),
                            Node {
                                position_type: PositionType::Absolute,
                                width: px(30),
                                height: px(30),
                                right: px(0),
                                bottom: px(0),
                                ..default()
                            },
                        ));
                    }
                });
            }
        });
        label(
            roster,
            assets,
            server,
            Icon::Party,
            "Market crew · 2 of 3 ready",
        );
        roster
            .spawn((
                Surface::Message.image(server),
                Node {
                    max_width: percent(100),
                    padding: UiRect {
                        left: px(30),
                        right: px(30),
                        top: px(24),
                        bottom: px(34),
                    },
                    ..default()
                },
            ))
            .with_children(|message| {
                label(
                    message,
                    assets,
                    server,
                    Icon::Chat,
                    "Jun   Can we swap kits for the sound check?",
                );
            });
    });
    parent.spawn(row()).with_children(|trade| {
        trade.spawn(ui::text("Utility kit", assets.medium.clone(), 15., ui::INK));
        trade
            .spawn((
                Surface::Slot.image(server),
                Node {
                    width: px(78),
                    height: px(79.5),
                    ..row()
                },
            ))
            .with_child(Icon::Tools.image(server, 32.));
        trade.spawn(Icon::Trade.image(server, 28.));
        trade
            .spawn((
                Surface::Slot.image(server),
                Node {
                    width: px(78),
                    height: px(79.5),
                    ..row()
                },
            ))
            .with_child(Icon::Microphone.image(server, 32.));
        trade.spawn(ui::text(
            "Recording kit",
            assets.medium.clone(),
            15.,
            ui::INK,
        ));
    });
    parent.spawn(ui::text(
        "Trade with Jun · Awaiting confirmation",
        assets.semibold.clone(),
        15.,
        ui::INK,
    ));
}
