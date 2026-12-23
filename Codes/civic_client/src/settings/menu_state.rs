//! Shared settings dialog for application and gameplay menus.

use bevy::prelude::*;

#[derive(Resource, Default)]
pub(crate) struct SettingsMenu {
    pub open: bool,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub(crate) struct SettingsBackInput;

#[derive(Component)]
pub(super) struct SettingsDialog;

#[derive(Component)]
pub(super) struct SettingsTabs;

#[derive(Component)]
pub(super) struct SettingsBack;

#[derive(Component)]
pub(super) struct SettingsPage(pub(super) usize);
