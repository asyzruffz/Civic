//! Personal quests use the active assignment as their live objective.
//! Only settlement publishes a handoff or advances a story.
mod catalog;
mod progress;

pub use catalog::{Brief, Story};
pub use progress::{QuestLog, Record};
