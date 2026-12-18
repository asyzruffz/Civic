use bevy::prelude::*;
use civic_game::{Character, PLAYER_SPAWN, Position, market_geometry, targets};

pub(crate) fn setup_market(mut commands: Commands) {
    let (area, obstacles, terrain) = market_geometry();
    commands.insert_resource(area);
    commands.insert_resource(obstacles);
    commands.insert_resource(terrain);
    commands.spawn((Character, Position(PLAYER_SPAWN)));
    for target in targets() {
        commands.spawn((Position(target.position), target.interactable));
    }
}
