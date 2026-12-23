use bevy::prelude::*;
use civic_game::{GameData, QuestAnchor, SceneCatalog};

/// A playable market must resolve every route against the actual instantiated scene.
pub(crate) fn check_locations(world: &mut World) -> Result<(), String> {
    let mut anchors = world.query::<&QuestAnchor>();
    let Some(data) = world.get_resource::<GameData>() else {
        return Ok(());
    };
    if world.resource::<SceneCatalog>().default_location() != data.market.location {
        return Ok(());
    }
    for key in data
        .market
        .contacts
        .iter()
        .map(|c| &c.key)
        .chain(data.market.sites.iter().map(|s| &s.key))
    {
        if anchors.iter(world).filter(|a| a.0 == *key).count() != 1 {
            return Err(format!(
                "market.ron: expected a single InteractionPoint for {key} in {}",
                data.market.location
            ));
        }
    }
    Ok(())
}
