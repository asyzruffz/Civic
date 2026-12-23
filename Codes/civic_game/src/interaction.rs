use bevy::prelude::*;

pub const CAREER_BOARD_KEY: &str = "career.board";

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_nearest_reachable_target() {
        let target = |range| Interactable {
            range,
            interaction: Interaction::Dialogue {
                speaker: None,
                messages: vec!["test".into()],
            },
        };
        let near = target(2.0);
        assert!(nearest_interaction(Vec3::ZERO, [(Vec3::Y * 3., &near)]).is_none());
        let far = target(5.0);
        let out = target(1.0);
        let selected = nearest_interaction(
            Vec3::ZERO,
            [
                (Vec3::new(3.0, 0., 0.0), &far),
                (Vec3::new(1.0, 0., 0.0), &near),
                (Vec3::new(0.0, 0., 2.0), &out),
            ],
        )
        .unwrap();
        assert!(std::ptr::eq(selected, &near.interaction));
        assert!(nearest_interaction(Vec3::ZERO, [(Vec3::new(0.0, 0., 2.0), &out)]).is_none());
    }
}
