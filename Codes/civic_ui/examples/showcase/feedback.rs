use super::{DemoModal, heading, row};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, UiAssets};

#[derive(Component)]
pub struct ModalStatus;

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::panel(assets)).with_children(|p| {
        heading(
            p,
            assets,
            "Feedback",
            "Clear status, progress, and helpful next steps",
        );
        p.spawn(ui::toast(
            assets,
            "Changes saved",
            "Your updates are ready to view.",
        ));
        p.spawn(ui::alert(
            assets,
            "Maintenance scheduled",
            "Some services may be unavailable.",
            true,
        ));
        p.spawn(row()).with_children(|r| {
            r.spawn((
                ui::text("Progress", assets.semibold.clone(), 12.0, ui::INK),
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
            ));
            r.spawn(ui::text("75%", assets.medium.clone(), 11.0, ui::MUTED));
        });
        p.spawn(ui::progress(assets, 0.75));
        p.spawn(row()).with_children(|r| {
            r.spawn(ui::spinner());
            r.spawn(ui::text("Loading", assets.regular.clone(), 12.0, ui::MUTED));
        });
        p.spawn(ui::skeleton(100.0));
        p.spawn(ui::skeleton(85.0));
        p.spawn(ui::skeleton(65.0));
        p.spawn((
            Node {
                width: percent(100),
                height: px(1),
                margin: UiRect::vertical(px(3)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.87, 0.84, 0.79)),
        ));
        p.spawn(ui::empty_state(
            assets,
            "No results found",
            "Try another search or adjust your filters.",
        ));
        p.spawn((
            ui::button(assets, "Open confirmation", ButtonStyle::Primary),
            TabIndex(0),
            observe(
                |_: On<Activate>, mut dialogs: Query<&mut ui::ModalState, With<DemoModal>>| {
                    for mut dialog in &mut dialogs {
                        dialog.result = None;
                        dialog.open = true;
                    }
                },
            ),
        ));
        p.spawn((
            ui::text(
                "Try the confirmation dialog",
                assets.regular.clone(),
                11.0,
                ui::MUTED,
            ),
            ModalStatus,
        ));
    });
}
