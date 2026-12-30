//! Authoritative gameplay snapshot and reply handling.
mod replies;
mod state;

pub(crate) use state::{AssignmentChanged, GameplayState, StorageGranted, StorageRequested};

use super::Session;
use crate::flow::Screen;
use bevy::prelude::*;
use civic_game::GameData;

#[derive(SystemSet, Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct GameplayReplies;

pub(crate) struct GameplaySessionPlugin;

impl Plugin for GameplaySessionPlugin {
    fn build(&self, app: &mut App) {
        if !app.world().contains_resource::<GameplayState>()
            && let Some(data) = app.world().get_resource::<GameData>()
        {
            app.insert_resource(GameplayState::new(data));
        }
        app.add_systems(
            Update,
            replies::receive
                .in_set(GameplayReplies)
                .run_if(in_state(Screen::Gameplay))
                .run_if(resource_exists::<GameplayState>)
                .run_if(resource_exists::<Session>),
        )
        .add_systems(OnExit(Screen::Gameplay), reset_state);
    }
}

pub(crate) fn install(app: &mut App) {
    if !app.is_plugin_added::<GameplaySessionPlugin>() {
        app.add_plugins(GameplaySessionPlugin);
    }
}

pub(crate) fn reset_state(mut state: Option<ResMut<GameplayState>>, data: Option<Res<GameData>>) {
    if let (Some(state), Some(data)) = (&mut state, data) {
        **state = GameplayState::new(&data);
    }
}
