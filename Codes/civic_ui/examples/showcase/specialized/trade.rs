use super::layout::{
    action, actions_row, heading, muted, primary_action, row, screen_row, section, slot, text,
};
use bevy::prelude::*;
use civic_ui::{GameplayIcon as Icon, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(server, 370.)).with_children(|you| {
            heading(you, assets, server, Icon::Inventory, "Your offer");
            muted(you, assets, "AWAITING YOUR CONFIRMATION");
            you.spawn(row()).with_children(|items| {
                slot(
                    items,
                    assets,
                    server,
                    Icon::Tools,
                    "Utility kit",
                    "Quantity: 1",
                    false,
                );
            });
            text(
                you,
                assets,
                "The item is reserved while this trade is being confirmed.",
            );
        });
        screen.spawn(section(server, 370.)).with_children(|other| {
            heading(other, assets, server, Icon::Trade, "Jun's offer");
            muted(other, assets, "AWAITING JUN'S CONFIRMATION");
            other.spawn(row()).with_children(|items| {
                slot(
                    items,
                    assets,
                    server,
                    Icon::Microphone,
                    "Recording kit",
                    "Quantity: 1",
                    false,
                );
            });
            text(
                other,
                assets,
                "Review both offers before confirming the exchange.",
            );
        });
    });
    parent.spawn(row()).with_children(|footer| {
        footer
            .spawn(section(server, 720.))
            .with_children(|summary| {
                text(
                    summary,
                    assets,
                    "Both players must confirm. Canceling or expiry releases reserved items.",
                );
                summary.spawn(actions_row()).with_children(|actions| {
                    action(actions, assets, "Cancel offer");
                    primary_action(actions, assets, "Confirm trade");
                });
            });
    });
}
