mod animation_settings;
mod control;
mod controlled;
mod locomotion;
mod presentation;
mod spawn;
#[cfg(test)]
mod tests;
mod view;

pub use animation_settings::AnimationSpeedSettings;
pub use controlled::LocallyControlled;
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
            .add_systems(
                Update,
                locomotion.in_set(crate::animation::AnimationControlSystems::Select),
            )
            .add_systems(
                PostUpdate,
                synchronize.before(bevy::transform::TransformSystems::Propagate),
            );
    }
}
