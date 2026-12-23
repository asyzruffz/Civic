//! Shared simulation, independent of client input and rendering.
mod assets;
mod career;
mod character;
mod data;
mod interaction;
mod movement;
mod quests;
mod scene;
mod simulation;
mod skills;
mod work;
mod world;

pub use assets::{ASSET_ROOT_ENV, AssetRoot, valid_asset_path};
pub use career::{Career, CareerAction, CareerError, Profession, Profile, Rank, Report};
pub use character::{Character, Position};
pub use data::{Contact, GameData, GameDataPlugin, Market, QuestAnchor, Site};
pub use interaction::{CAREER_BOARD_KEY, Interactable, Interaction, nearest_interaction};
pub use movement::{
    MoveIntent, MovementPlugin, MovementResolution, MovementSettings, RunIntent, Velocity,
};
pub use quests::{Brief, QuestLog, Record, Story};
pub use scene::*;
pub use simulation::SimulationPlugin;
pub use skills::*;
pub use work::*;
pub use world::{
    AreaObstacle, AreaObstacles, CharacterCollision, RaisedLanding, Terrain, WorldLanding,
};
