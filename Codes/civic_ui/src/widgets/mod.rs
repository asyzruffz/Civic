mod character_dialogue;
mod continue_button;
mod controls;
mod display;
mod feedback;
mod navigation;
mod scroll;
mod tooltip;
mod tooltip_placement;

pub use character_dialogue::{CharacterDialogue, DialogueAdvance, character_dialogue};
pub use controls::*;
pub use display::*;
pub use feedback::*;
pub use navigation::*;
pub use scroll::*;
pub use tooltip::Tooltip;

pub(crate) use character_dialogue::sync_character_dialogue;
pub(crate) use continue_button::sync_continue;
pub(crate) use controls::sync_widgets;
pub(crate) use display::sync_tables;
pub(crate) use feedback::{animate_spinners, close_modal_on_escape};
pub(crate) use navigation::sync_navigation;
pub(crate) use tooltip::{cleanup_tooltips, prepare_tooltips, update_tooltips};
pub(crate) use tooltip_placement::constrain_tooltips;
