#[cfg(test)]
mod tests;

use bevy::prelude::*;

/// An interaction offered by a world entity.
#[derive(Component, Clone, Debug)]
pub struct Interactable {
    pub range: f32,
    pub interaction: Interaction,
}

#[derive(Clone, Debug)]
pub enum Interaction {
    CareerBoard,
    Quest(String),
    Dialogue {
        speaker: Option<String>,
        messages: Vec<String>,
    },
}

/// Select the closest reachable target in the world.
pub fn nearest_interaction<'a>(
    origin: Vec3,
    targets: impl IntoIterator<Item = (Vec3, &'a Interactable)>,
) -> Option<&'a Interaction> {
    targets
        .into_iter()
        .filter_map(|(position, target)| {
            let distance = origin.distance_squared(position);
            (distance <= target.range * target.range).then_some((distance, &target.interaction))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, interaction)| interaction)
}
