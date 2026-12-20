//! Gameplay-wide local pause overlay.

use crate::{flow::Screen, input::GameplayInputBlocked, settings::SettingsMenu};
use bevy::prelude::*;
use civic_ui::DialogState;

use super::*;

pub(super) fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    settings: Res<SettingsMenu>,
    mut menu: ResMut<PauseMenu>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    if !screen.get().is_gameplay() {
        menu.open = false;
    } else if !settings.open && !blocked.console && keys.just_pressed(KeyCode::Escape) {
        menu.open = !menu.open;
    }
    blocked.pause_menu = menu.open;
}

pub(super) fn sync(menu: Res<PauseMenu>, mut dialogs: Query<&mut DialogState, With<PauseDialog>>) {
    for mut dialog in &mut dialogs {
        dialog.open = menu.open;
    }
}
