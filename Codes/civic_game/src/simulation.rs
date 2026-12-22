use crate::{AreaObstacles, CharacterCollision, Terrain};
use bevy::prelude::*;

pub struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CharacterCollision>()
            .init_resource::<AreaObstacles>()
            .init_resource::<Terrain>();
    }
}
