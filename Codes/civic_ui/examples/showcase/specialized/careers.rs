use super::layout::{
    action, actions_row, heading, muted, primary_action, row, screen_row, section, text,
};
use bevy::prelude::*;
use civic_ui::{self as ui, GameplayIcon as Icon, GameplaySurface as Surface, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(assets, 535.)).with_children(|path| {
            heading(
                path,
                assets,
                Icon::Named("student".into()),
                "Your career path",
            );
            muted(path, assets, "SELECT A PROFESSION TO REVIEW ITS PLACEMENT");
            path.spawn(row()).with_children(|steps| {
                for (icon, name, state) in [
                    (Icon::Named("student".into()), "Student", "Completed"),
                    (Icon::Named("musician".into()), "Musician", "Current"),
                    (Icon::Named("actor".into()), "Actor", "Available"),
                ] {
                    steps
                        .spawn(Node {
                            width: px(135),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            row_gap: px(4),
                            ..default()
                        })
                        .with_children(|step| {
                            step.spawn((
                                Surface::Career.image(assets),
                                Node {
                                    width: px(88),
                                    height: px(90),
                                    align_items: AlignItems::Center,
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                            ))
                            .with_child(icon.image(assets, 34.));
                            step.spawn(ui::text(name, assets.semibold.clone(), 15., ui::INK));
                            step.spawn(ui::text(state, assets.regular.clone(), 12., ui::MUTED));
                        });
                }
            });
            text(
                path,
                assets,
                "Unlocked professions remain available when you change careers.",
            );
        });
        screen.spawn(section(assets, 340.)).with_children(|detail| {
            heading(
                detail,
                assets,
                Icon::Named("actor".into()),
                "Actor placement",
            );
            muted(detail, assets, "AVAILABLE  /  SUPERVISED");
            text(
                detail,
                assets,
                "Rehearse a scene with a partner after a cast change.",
            );
            text(
                detail,
                assets,
                "Your Musician skill, Audience awareness, is compatible.",
            );
            muted(
                detail,
                assets,
                "Complete the placement to unlock Actor assignments.",
            );
            detail.spawn(actions_row()).with_children(|actions| {
                action(actions, assets, "Review skills");
                primary_action(actions, assets, "View placement");
            });
        });
    });
}
