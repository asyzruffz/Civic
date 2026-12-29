use bevy::prelude::*;
use civic_game::{GameData, InteractionPoint, SceneCatalog};
use std::collections::HashMap;

/// A playable location must resolve every route against the actual instantiated scene.
pub(crate) fn check_locations(world: &mut World) -> Result<(), String> {
    let mut points = world.query::<&InteractionPoint>();
    let Some(data) = world.get_resource::<GameData>() else {
        return Ok(());
    };
    if world.resource::<SceneCatalog>().default_location() != data.rules.location {
        return Ok(());
    }
    let mut counts = HashMap::new();
    for point in points.iter(world) {
        *counts.entry(point.dialogue.as_str()).or_insert(0) += 1;
    }
    for key in counts.keys().filter(|key| key.starts_with("locker.")) {
        if data.locker_site(key).is_none() || counts[key] != 1 {
            return Err(format!(
                "Expected one locker at a valid home station for {key}"
            ));
        }
    }
    for key in data
        .rules
        .contacts
        .iter()
        .map(|c| &c.key)
        .chain(data.rules.sites.iter().map(|s| &s.key))
        .chain([&data.rules.board])
    {
        if counts.get(key.as_str()) != Some(&1) {
            return Err(format!(
                "rules: expected a single InteractionPoint for {key} in {}",
                data.rules.location
            ));
        }
    }
    Ok(())
}
