//! Shared simulation, independent of client input and rendering.
mod assets;
mod career;
mod character;
mod data;
mod interaction;
mod inventory;
mod movement;
mod physics;
mod quests;
mod scene;
mod simulation;
mod skills;
mod work;
mod world;

pub use assets::{AssetManifest, AssetRoot, valid_asset_path};
pub use career::{Career, CareerAction, CareerError, Profession, Profile, Rank, Report};
pub use character::{Character, Facing, Position};
pub use data::{
    CareerBalance, CareerRules, Contact, GameData, GameDataPlugin, QualityBonus, QuestAnchor, Site,
};
pub use interaction::{Interactable, Interaction, nearest_interaction};
pub use inventory::*;
pub use movement::{
    MoveIntent, MovementPlugin, MovementResolution, MovementSettings, RunIntent, Velocity,
};
pub use physics::CivicPhysicsPlugin;
pub use quests::{Brief, QuestLog, Record, Story};
pub use scene::*;
pub use simulation::SimulationPlugin;
pub use skills::*;
pub use work::*;
pub use world::{
    AreaBox, AreaCapsule, AreaCollider, AreaSphere, CharacterCollision, RaisedLanding, Terrain,
    WorldLanding,
};
