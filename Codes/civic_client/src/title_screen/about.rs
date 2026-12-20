//! The application's opening scene and its local menu state.

use bevy::{
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, UiAssets};

use crate::app_info;

use super::*;

pub(super) fn spawn_about(panel: &mut ChildSpawnerCommands, assets: &UiAssets, version: &str) {
    panel.spawn(ui::text(
        format!("About {}", app_info::NAME),
        assets.bold.clone(),
        20.0,
        ui::INK,
    ));
    panel.spawn(ui::text(
        format!("{} {}", app_info::NAME, app_info::DESCRIPTION),
        assets.regular.clone(),
        14.0,
        ui::INK,
    ));
    panel.spawn(ui::text(
        format!("Version {version}"),
        assets.medium.clone(),
        12.0,
        ui::MUTED,
    ));
    panel.spawn(ui::text(
        format!("© {} {}", app_info::COPYRIGHT_YEAR, app_info::DEVELOPER),
        assets.regular.clone(),
        12.0,
        ui::MUTED,
    ));
    panel
        .spawn(Node {
            column_gap: px(8),
            row_gap: px(4),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|contact| {
            contact.spawn((
                ui::browser_link(assets, "Website", app_info::WEBSITE),
                TabIndex(0),
            ));
            contact.spawn(ui::text("·", assets.regular.clone(), 12.0, ui::MUTED));
            contact.spawn((
                ui::browser_link(assets, "Support Email", app_info::SUPPORT_EMAIL),
                TabIndex(0),
            ));
        });
    panel
        .spawn(Node {
            column_gap: px(8),
            flex_wrap: FlexWrap::Wrap,
            ..default()
        })
        .with_children(|links| {
            links.spawn((
                ui::browser_link(assets, "Privacy Policy", app_info::PRIVACY_POLICY),
                TabIndex(0),
            ));
            links.spawn(ui::text("·", assets.regular.clone(), 12.0, ui::MUTED));
            links.spawn((
                ui::browser_link(assets, "Terms of Service", app_info::TERMS_OF_SERVICE),
                TabIndex(0),
            ));
        });
    panel.spawn((
        ui::button(assets, "Back", ButtonStyle::Secondary),
        BackButton,
        TabIndex(0),
        observe(|_: On<Activate>, mut view: ResMut<MenuView>| *view = MenuView::Main),
    ));
}
