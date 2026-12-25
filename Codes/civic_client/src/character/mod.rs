mod control;
mod controlled;
mod locomotion;
mod presentation;
mod skin;
mod spawn;
#[cfg(test)]
mod tests;
mod view;

use crate::animation::AnimationControlSystems;
use bevy::transform::TransformSystems;
pub use civic_protocol::AnimationSpeedSettings;
pub use controlled::LocallyControlled;
pub(crate) use skin::{CharacterSkin, apply_skins};
pub use spawn::spawn_character;
pub use view::CharacterView;

use crate::input::ControlSystems;
use bevy::prelude::*;
use control::*;
use locomotion::*;
use presentation::*;

pub struct CharacterPresentationPlugin;

impl Plugin for CharacterPresentationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<AnimationSpeedSettings>()
            .add_systems(PreUpdate, control.in_set(ControlSystems::Character))
            .add_systems(Update, locomotion.in_set(AnimationControlSystems::Select))
            .add_systems(PostUpdate, synchronize.before(TransformSystems::Propagate));
    }
}
