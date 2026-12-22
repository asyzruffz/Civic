//! Shared simulation, independent of client input and rendering.
mod assets;
mod character;
mod interaction;
mod movement;
mod scene;
mod simulation;
mod world;

pub use assets::{ASSET_ROOT_ENV, AssetRoot, valid_asset_path};
pub use character::{Character, Position};
pub use interaction::{Interactable, Interaction, nearest_interaction};
pub use movement::{
    MoveIntent, MovementPlugin, MovementResolution, MovementSettings, RunIntent, Velocity,
};
pub use scene::*;
pub use simulation::SimulationPlugin;
pub use world::{
    AreaObstacle, AreaObstacles, CharacterCollision, RaisedLanding, Terrain, WorldLanding,
};
