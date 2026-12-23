use super::layout::{
    action, actions_row, heading, muted, primary_action, row, screen_row, section, slot, text,
};
use bevy::prelude::*;
use civic_ui::{GameplayIcon as Icon, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(server, 530.)).with_children(|left| {
            heading(
                left,
                assets,
                server,
                Icon::Inventory,
                "Prepare your loadout",
            );
            muted(
                left,
                assets,
                "PLAY THE MARKET   /   MUSICIAN   /   SATURDAY",
            );
            text(
                left,
                assets,
                "Choose the equipment you will bring to the performance.",
            );
            left.spawn(row()).with_children(|items| {
                slot(
                    items,
                    assets,
                    server,
                    Icon::Microphone,
                    "Recording kit",
                    "Primary tool",
                    true,
                );
                slot(
                    items,
                    assets,
                    server,
                    Icon::Tools,
                    "Utility kit",
                    "Utility",
                    false,
                );
                slot(
                    items,
                    assets,
                    server,
                    Icon::Supplies,
                    "Supplies",
                    "3 available",
                    false,
                );
            });
            muted(left, assets, "Owned equipment remains yours after the job.");
        });
        screen.spawn(section(server, 340.)).with_children(|detail| {
            heading(detail, assets, server, Icon::Microphone, "Recording kit");
            muted(detail, assets, "OWNED  /  PRIMARY TOOL");
            text(
                detail,
                assets,
                "Reveals an audience cue during a performance.",
            );
            text(detail, assets, "Tradeoff: adds one work turn to setup.");
            heading(detail, assets, server, Icon::Effect, "Active preparation");
            text(detail, assets, "Rehearsed: reveals the next audience cue.");
            muted(
                detail,
                assets,
                "Expires after the next performance segment.",
            );
            detail.spawn(actions_row()).with_children(|actions| {
                action(actions, assets, "Change kit");
                primary_action(actions, assets, "Review job");
            });
        });
    });
}
