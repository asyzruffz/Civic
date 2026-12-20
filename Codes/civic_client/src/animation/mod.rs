mod binding;
mod playback;
mod playback_state;
mod request;
mod rig;
mod schedule;
#[cfg(test)]
mod tests;

pub use request::AnimationRequest;
pub use rig::AnimationRig;
pub use schedule::AnimationControlSystems;

use bevy::prelude::*;
use playback_state::*;
use rig::*;

pub struct AnimationPlaybackPlugin;

impl Plugin for AnimationPlaybackPlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                AnimationControlSystems::Select,
                AnimationControlSystems::Bind,
                AnimationControlSystems::Play,
            )
                .chain(),
        )
        .add_systems(
            Update,
            binding::bind_rigs.in_set(AnimationControlSystems::Bind),
        )
        .add_systems(
            Update,
            playback::play_requests.in_set(AnimationControlSystems::Play),
        );
    }
}
