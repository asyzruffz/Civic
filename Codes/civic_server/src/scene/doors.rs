//! Entrances are paired by authored key. Clients only send an interact request.
use bevy::prelude::*;
use civic_game::{
    AreaObstacle, AreaObstacles, Character, CharacterCollision, Doorway, Position, Velocity,
};
use civic_protocol::SessionResult;
use std::collections::HashMap;

fn clear(world: &mut World, target: Vec3) -> bool {
    let radius = world.resource::<CharacterCollision>().clearance_radius;
    let mut obstacles = world.query::<&AreaObstacle>();
    obstacles
        .iter(world)
        .chain(&world.resource::<AreaObstacles>().0)
        .all(|obstacle| !obstacle.blocks(target, radius))
}

pub(super) fn validate(world: &mut World) -> Result<(), String> {
    let mut pairs = HashMap::new();
    for (door, position) in world.query::<(&Doorway, &Position)>().iter(world) {
        let ends = pairs.entry(door.pair.clone()).or_insert([None; 2]);
        if ends[usize::from(door.exit)].replace(position.0).is_some() {
            return Err(format!("Duplicate doorway end for {}", door.pair));
        }
    }
    for (key, ends) in pairs {
        for end in ends {
            let target = end.ok_or_else(|| format!("Unpaired doorway {key}"))?;
            if !clear(world, target) {
                return Err(format!("Blocked doorway {key} at {target}"));
            }
        }
    }
    Ok(())
}

pub(crate) fn travel(world: &mut World) -> Option<SessionResult> {
    let mut doors = world.query::<(&Doorway, &Position)>();
    let (player, position) = world
        .query_filtered::<(Entity, &Position), With<Character>>()
        .single(world)
        .ok()?;
    let (door, _) = doors
        .iter(world)
        .filter(|(_, p)| p.0.distance(position.0) <= Doorway::RANGE)
        .min_by_key(|(_, p)| bevy::math::FloatOrd(p.0.distance_squared(position.0)))?;
    let mut targets = doors
        .iter(world)
        .filter(|(other, _)| door.pair == other.pair && door.exit != other.exit);
    let Some((_, destination)) = targets.next() else {
        return Some(SessionResult::Rejected("Door is disconnected".into()));
    };
    let target = destination.0;
    if targets.next().is_some() || !clear(world, target) {
        return Some(SessionResult::Rejected("Doorway is blocked".into()));
    }
    world
        .entity_mut(player)
        .insert((Position(target), Velocity::default()));
    Some(SessionResult::Travelled)
}
