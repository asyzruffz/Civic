mod lifecycle;
mod requests;
pub(crate) mod scenes;
mod state;
mod state_sync;

pub(crate) use state::Session;

use crate::flow::Screen;
use bevy::prelude::*;
use civic_protocol::CivicProtocolPlugin;
use lifecycle::*;
use lightyear::prelude::client::ClientPlugins;
use requests::*;
use scenes::{RemoteScenes, receive, reconcile, reset};
use state_sync::*;
use std::time::Duration;

pub(crate) struct SessionPlugin;

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ClientPlugins {
            tick_duration: Duration::from_secs_f64(1.0 / 64.0),
        })
        .add_plugins(CivicProtocolPlugin)
        .init_resource::<Session>()
        .init_resource::<RemoteScenes>()
        .add_systems(OnEnter(Screen::Loading), start)
        .add_systems(OnEnter(Screen::Loading), reset)
        .add_systems(OnEnter(Screen::Title), reset)
        .add_systems(OnEnter(Screen::Title), stop)
        .add_systems(
            Update,
            (reset, start)
                .chain()
                .run_if(in_state(Screen::Loading))
                .run_if(retry_requested),
        )
        .add_systems(
            Update,
            (
                poll,
                receive_state,
                receive,
                reconcile,
                receive_replies,
                send_requests,
                apply_state,
            )
                .chain(),
        )
        .add_systems(Update, scenes::recover.run_if(in_state(Screen::Sandbox)))
        .add_systems(FixedUpdate, send_input);
    }
}
