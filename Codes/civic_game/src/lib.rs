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
pub use scene::market::{
    AREA_HALF_SIZE, MarketLayout, MarketShop, MarketTarget, MarketVehicle, PLAYER_SPAWN,
    RAIL_HALF_THICKNESS, SHOP_SCALE, STALL_HALF_SIZE, ShopKind, VehicleKind,
    geometry as market_geometry, market_layout, targets,
};
pub use scene::*;
pub use simulation::SimulationPlugin;
pub use world::{AreaObstacle, AreaObstacles, PlayableArea, RaisedLanding, Terrain, WorldLanding};
