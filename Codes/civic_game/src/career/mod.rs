//! Shared progression rules and the authored market career graph.
mod catalog;
mod progress;
mod rewards;

pub use catalog::{Profession, Profile};
pub use progress::{Career, CareerAction, CareerError, Rank};
pub use rewards::Report;
