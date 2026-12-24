mod bindings;
mod blocking;
mod player_input;
mod sampling;
mod schedule;
#[cfg(test)]
mod tests;

use bevy::input::InputSystems;
pub(crate) use bindings::{Action, BoundKeys, KeyBindings};
pub use blocking::{GameplayInputBlocked, InputBlocker};
pub use player_input::PlayerInput;
pub use schedule::ControlSystems;

use bevy::prelude::*;
use sampling::*;

pub struct PlayerInputPlugin;

impl Plugin for PlayerInputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerInput>()
            .init_resource::<GameplayInputBlocked>()
            .init_resource::<KeyBindings>()
            .configure_sets(
                PreUpdate,
                (
                    ControlSystems::UpdateBlocking,
                    ControlSystems::Sample,
                    ControlSystems::Camera,
                    ControlSystems::Character,
                )
                    .chain()
                    .after(InputSystems),
            )
            .add_systems(PreUpdate, sample.in_set(ControlSystems::Sample));
    }
}
