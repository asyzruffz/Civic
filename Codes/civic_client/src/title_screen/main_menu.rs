//! The application's opening scene and its local menu state.

use bevy::{
    app::AppExit,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, ButtonStyle, UiAssets};

use crate::flow::Screen;
use crate::settings;

use super::*;

pub(super) fn spawn_main_menu(panel: &mut ChildSpawnerCommands, assets: &UiAssets) {
    panel.spawn((
        ui::button(assets, "Play", ButtonStyle::Primary),
        PlayButton,
        TabIndex(0),
        observe(|_: On<Activate>, mut next: ResMut<NextState<Screen>>| next.set(Screen::Loading)),
    ));
    panel.spawn((
        ui::button(assets, "Settings", ButtonStyle::Secondary),
        SettingsButton,
        TabIndex(0),
        observe(settings::open),
    ));
    panel
        .spawn(Node {
            width: percent(100),
            column_gap: px(10),
            ..default()
        })
        .with_children(|actions| {
            actions.spawn((
                ui::button(assets, "About", ButtonStyle::Secondary),
                AboutButton,
                TabIndex(0),
                observe(|_: On<Activate>, mut view: ResMut<MenuView>| *view = MenuView::About),
            ));
            actions.spawn((
                ui::button(assets, "Quit", ButtonStyle::Secondary),
                TabIndex(0),
                observe(|_: On<Activate>, mut commands: Commands| {
                    commands.write_message(AppExit::Success);
                }),
            ));
        });
}
