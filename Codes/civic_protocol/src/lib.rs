//! Network-facing data shared by client and server adapters.

use bevy::prelude::*;
use lightyear::prelude::*;

mod character;
mod entity;

/// Increment when the interpretation of the protocol changes incompatibly.
pub const PROTOCOL_VERSION: u32 = 1;

pub use character::{CharacterState, MovementInput};
pub use entity::NetworkEntityId;

/// Registers the shared message types after Lightyear's client or server plugins.
pub struct CivicProtocolPlugin;

/// Carries frequently refreshed movement samples and state.
pub struct MovementChannel;

impl Plugin for CivicProtocolPlugin {
    fn build(&self, app: &mut App) {
        app.add_channel::<MovementChannel>(ChannelSettings {
            mode: ChannelMode::SequencedUnreliable,
            ..default()
        })
        .add_direction(NetworkDirection::Bidirectional);
        app.register_message::<MovementInput>()
            .add_direction(NetworkDirection::ClientToServer);
        app.register_message::<CharacterState>()
            .add_direction(NetworkDirection::ServerToClient);
    }
}
