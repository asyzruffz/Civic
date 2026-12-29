//! Network-facing data shared by client and server adapters.

mod channel;
mod character;
mod entity;
mod scene;
mod session;

pub use channel::{MovementChannel, SessionChannel};
pub use character::{CharacterState, MovementInput};
pub use entity::NetworkEntityId;
pub use scene::{GeneratedChoice, SceneFootprint, ScenePlacement, SceneSnapshot};
pub use session::{
    AnimationSpeedSettings, ServerBootstrap, ServerReady, SessionCommand, SessionOperation,
    SessionReply, SessionResult,
};

use bevy::prelude::*;
use lightyear::prelude::*;
use std::time::Duration;

/// Shared simulation and transport cadence (64 Hz).
pub const TICK_DURATION: Duration = Duration::from_nanos(1_000_000_000 / 64);

/// Only increment when the interpretation of the protocol changes incompatibly
/// compared to the previous minor version.
pub const PROTOCOL_VERSION: u32 = 17;

/// Registers the shared message types after Lightyear's client or server plugins.
pub struct CivicProtocolPlugin;

impl Plugin for CivicProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_channel::<MovementChannel>(ChannelSettings {
            mode: ChannelMode::SequencedUnreliable,
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.add_channel::<SessionChannel>(ChannelSettings {
            mode: ChannelMode::OrderedReliable(ReliableSettings::default()),
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.register_message::<MovementInput>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<CharacterState>()
            .add_direction(NetworkDirection::ServerToClient);
        app.register_message::<SessionCommand>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<SessionReply>()
            .add_direction(NetworkDirection::ServerToClient);
        app.register_message::<SceneSnapshot>()
            .add_direction(NetworkDirection::ServerToClient);
    }
}
