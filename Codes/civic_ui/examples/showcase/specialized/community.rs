use super::layout::{
    action, actions_row, heading, muted, primary_action, row, screen_row, section, text,
};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets, server: &AssetServer) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(server, 510.)).with_children(|roster| {
            heading(
                roster,
                assets,
                server,
                Icon::Company,
                "Alder Sound Cooperative",
            );
            muted(roster, assets, "CONTRACT PLANNING  /  PLAY THE MARKET");
            text(
                roster,
                assets,
                "Provisional claim: assemble the crew before confirmation.",
            );
            roster.spawn(row()).with_children(|crew| {
                for (name, role, ready) in [
                    ("Mara", "Musician", true),
                    ("Jun", "Support", true),
                    ("Leo", "Sound", false),
                ] {
                    crew.spawn(Node {
                        width: px(120),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        ..default()
                    })
                    .with_children(|member| {
                        member
                            .spawn((
                                Surface::Member.image(server),
                                Node {
                                    width: px(76),
                                    height: px(80),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                            ))
                            .with_children(|disc| {
                                disc.spawn(ui::text(name, assets.bold.clone(), 15., ui::INK));
                                if ready {
                                    disc.spawn((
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
                        member.spawn(ui::text(role, assets.medium.clone(), 14., ui::INK));
                        member.spawn(ui::text(
                            if ready { "Accepted" } else { "Invited" },
                            assets.regular.clone(),
                            12.,
                            ui::MUTED,
                        ));
                    });
                }
            });
            muted(roster, assets, "Each player accepts their own role.");
        });
        screen.spawn(section(server, 340.)).with_children(|detail| {
            heading(detail, assets, server, Icon::Party, "Crew status");
            text(detail, assets, "2 of 3 roles accepted.");
            text(
                detail,
                assets,
                "The claim and provisional holds expire if the crew is not assembled in time.",
            );
            heading(detail, assets, server, Icon::Chat, "Latest message");
            text(
                detail,
                assets,
                "Jun: Can we swap kits before the sound check?",
            );
            detail.spawn(actions_row()).with_children(|actions| {
                action(actions, assets, "View roster");
                primary_action(actions, assets, "Open chat");
            });
        });
    });
}
