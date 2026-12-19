//! Shared simulation, independent of client input and rendering.
mod character;
mod interaction;
mod movement;
mod scene;
mod world;

pub use character::{Character, Position};
pub use interaction::{Interactable, Interaction, nearest_interaction};
pub use movement::{
    MoveIntent, MovementResolution, MovementSettings, RunIntent, SimulationPaused,
    SimulationPlugin, Velocity,
};
pub use scene::market::{
    AREA_HALF_SIZE, MarketTarget, PLAYER_SPAWN, geometry as market_geometry, targets,
};
pub use world::{AreaObstacle, AreaObstacles, PlayableArea, RaisedLanding, Terrain};
