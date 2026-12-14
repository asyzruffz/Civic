use super::{heading, row};
use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(ui::panel(assets)).with_children(|p| {
        heading(p, assets, "Controls", "Buttons, fields and selection");
        p.spawn(row()).with_children(|r| {
            r.spawn((
                ui::button(assets, "Primary", ButtonStyle::Primary),
                TabIndex(0),
            ));
            r.spawn((
                ui::button(assets, "Secondary", ButtonStyle::Secondary),
                TabIndex(0),
            ));
            r.spawn(ui::disabled_button(assets, "Disabled"));
        });
        p.spawn(row()).with_children(|r| {
            r.spawn((ui::checkbox(assets, "Checked", true), TabIndex(0)));
            r.spawn((ui::checkbox(assets, "Unchecked", false), TabIndex(0)));
        });
        p.spawn(row()).with_children(|r| {
            r.spawn((ui::switch(assets, "Notifications", true), TabIndex(0)));
            r.spawn((ui::radio_group(), TabIndex(0)))
                .with_children(|group| {
                    group.spawn(ui::radio_option(assets, "A", true));
                    group.spawn(ui::radio_option(assets, "B", false));
                });
        });
        p.spawn(ui::text(
            "EMAIL ADDRESS",
            assets.semibold.clone(),
            10.0,
            ui::MUTED,
        ));
        p.spawn((ui::text_input(assets, "hello@civic.example"), TabIndex(0)));
        p.spawn(ui::text(
            "SLIDER · DRAG OR USE ARROW KEYS",
            assets.semibold.clone(),
            10.0,
            ui::MUTED,
        ));
        p.spawn((ui::slider(assets, 0.7), TabIndex(0)));
        p.spawn(row()).with_children(|r| {
            r.spawn((
                ui::button(assets, "Try an action", ButtonStyle::Secondary),
                TabIndex(0),
                observe(|_: On<Activate>| info!("Showcase action activated")),
            ));
            r.spawn((
                ui::text_link(assets, "Text link"),
                TabIndex(0),
                observe(|_: On<Activate>| info!("Showcase text link activated")),
            ));
        });
    });
}
