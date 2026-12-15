//! Shared simulation, independent of client input and rendering.
mod movement;
mod world;

pub use movement::{Character, MoveIntent, Position, SimulationPlugin};
pub use world::WalkingArea;
