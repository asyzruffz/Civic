//! Gameplay-specific interaction UI.
mod character_dialogue;
mod continue_button;
mod dialogue_assets;
#[cfg(test)]
mod tests;

pub use character_dialogue::*;
pub use continue_button::*;
pub use dialogue_assets::*;

pub(crate) use character_dialogue::sync_character_dialogue;
pub(crate) use continue_button::sync_dialogue_buttons;
