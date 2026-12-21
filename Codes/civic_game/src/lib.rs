//! Shared simulation, independent of client input and rendering.
mod character;
mod interaction;
mod movement;
mod scene;
mod simulation;
mod world;

pub use character::{Character, Position};
pub use interaction::{Interactable, Interaction, nearest_interaction};
pub use movement::{
    MoveIntent, MovementPlugin, MovementResolution, MovementSettings, RunIntent, Velocity,
};
pub use scene::*;
pub use simulation::SimulationPlugin;
pub use world::{AreaObstacle, AreaObstacles, PlayableArea, RaisedLanding, Terrain, WorldLanding};
