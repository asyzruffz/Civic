//! Gameplay-wide local pause overlay.

use crate::{
    flow::Screen,
    settings::{self},
};
use bevy::{
    app::AppExit,
    input_focus::tab_navigation::TabIndex,
    prelude::*,
    ui_widgets::{Activate, observe},
};
use civic_ui::{self as ui, DialogInitialFocus, UiAssets};

use super::*;

pub(super) fn setup(mut commands: Commands, assets: Res<UiAssets>) {
    commands
        .spawn((ui::dialog(), PauseDialog))
        .with_children(|root| {
            root.spawn(ui::dialog_panel(&assets))
                .with_children(|panel| {
                    panel.spawn((
                        ui::button(&assets, "Resume", ui::ButtonStyle::Primary),
                        DialogInitialFocus,
                        TabIndex(0),
                        observe(|_: On<Activate>, mut menu: ResMut<PauseMenu>| menu.open = false),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Settings", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(settings::open),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Return to Menu", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(
                            |_: On<Activate>,
                             mut menu: ResMut<PauseMenu>,
                             mut next: ResMut<NextState<Screen>>| {
                                menu.open = false;
                                next.set(Screen::Title);
                            },
                        ),
                    ));
                    panel.spawn((
                        ui::button(&assets, "Quit", ui::ButtonStyle::Secondary),
                        TabIndex(0),
                        observe(|_: On<Activate>, mut commands: Commands| {
                            commands.write_message(AppExit::Success);
                        }),
                    ));
                });
        });
}
