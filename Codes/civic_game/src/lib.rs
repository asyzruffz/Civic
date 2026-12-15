//! Shared simulation, independent of client input and rendering.
mod character;
mod movement;
mod world;

pub use character::{Character, Position};
pub use movement::{MoveIntent, SimulationPaused, SimulationPlugin, Velocity};
pub use world::WalkingArea;
