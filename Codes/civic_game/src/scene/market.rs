//! Data for the market scene.

use crate::{Interactable, Interaction};
use bevy::prelude::*;

/// A market target's shared gameplay and presentation identity.
pub struct MarketTarget {
    pub position: Vec2,
    pub resident: bool,
    pub interactable: Interactable,
}

/// Definitions used to create authoritative targets and their client views.
pub fn targets() -> Vec<MarketTarget> {
    let definitions: [(Vec2, bool, Option<&str>, &[&str]); 4] = [
        (
            Vec2::new(3.0, 3.0),
            true,
            Some("Mara"),
            &[
                "Welcome to the market! There's always something happening here.",
                "Residents gather here to trade and share news.",
                "Take your time exploring the neighborhood.",
            ],
        ),
        (
            Vec2::new(-4.0, 3.0),
            true,
            Some("Alex"),
            &["Have a look around. The neighborhood is yours to explore."],
        ),
        (
            Vec2::new(0.0, 5.0),
            false,
            None,
            &["A community notice board. Local announcements will appear here."],
        ),
        (
            Vec2::new(5.0, 0.0),
            false,
            None,
            &["A market display with information for visitors."],
        ),
    ];
    definitions
        .into_iter()
        .map(|(position, resident, speaker, messages)| MarketTarget {
            position,
            resident,
            interactable: Interactable {
                range: 2.5,
                interaction: Interaction::Dialogue {
                    speaker: speaker.map(str::to_owned),
                    messages: messages
                        .iter()
                        .map(|message| (*message).to_owned())
                        .collect(),
                },
            },
        })
        .collect()
}
