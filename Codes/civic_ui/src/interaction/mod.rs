//! Gameplay-specific interaction UI.
mod character_dialogue;
mod continue_button;

pub use character_dialogue::{CharacterDialogue, DialogueAdvance, character_dialogue};

pub(crate) use character_dialogue::sync_character_dialogue;
pub(crate) use continue_button::sync_continue;
