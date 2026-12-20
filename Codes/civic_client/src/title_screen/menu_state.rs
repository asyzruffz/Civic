//! The application's opening scene and its local menu state.

use bevy::prelude::*;

#[derive(Resource)]
pub(super) struct AppVersion(pub(super) &'static str);

#[derive(Component)]
pub(super) struct TitleEntity;

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub(super) enum MenuView {
    #[default]
    Main,
    About,
}

#[derive(Component)]
pub(super) struct MenuPanel(pub(super) MenuView);

#[derive(Component)]
pub(super) struct PlayButton;

#[derive(Component)]
pub(super) struct SettingsButton;

#[derive(Component)]
pub(super) struct AboutButton;

#[derive(Component)]
pub(super) struct BackButton;
