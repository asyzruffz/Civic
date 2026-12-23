//! Shared settings dialog for application and gameplay menus.

use super::*;

use crate::input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings};
use bevy::{prelude::*, ui_widgets::Activate};

pub(crate) fn open(_: On<Activate>, mut settings: ResMut<SettingsMenu>) {
    settings.open = true;
}

pub(super) fn close_on_back(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    mut settings: ResMut<SettingsMenu>,
    rebinding: Res<controls::RebindState>,
) {
    if settings.open && rebinding.pending.is_none() && bindings.just_pressed(Action::Back, &keys) {
        settings.open = false;
    }
}

pub(super) fn block_input(settings: Res<SettingsMenu>, mut blocked: ResMut<GameplayInputBlocked>) {
    blocked.set(InputBlocker::Settings, settings.open);
}
