//! Data for the market scene.

use crate::{
    AreaObstacle, AreaObstacles, Interactable, Interaction, PlayableArea, RaisedLanding, Terrain,
};
use bevy::prelude::*;

pub const AREA_HALF_SIZE: f32 = 38.0;
pub const PLAYER_SPAWN: Vec2 = Vec2::new(0.0, 1.0);

/// The walkable area and collision geometry of the market.
pub fn geometry() -> (PlayableArea, AreaObstacles, Terrain) {
    let area = PlayableArea {
        half_size: Vec2::splat(AREA_HALF_SIZE),
        ..default()
    };
    let landing = RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    };
    let mut obstacles = Vec::new();
    let mut solid = |center, half_size| obstacles.push(AreaObstacle { center, half_size });
    for (center, half_size) in [
        (Vec2::new(-16.0, -30.4), Vec2::new(1.9, 1.1)),
        (Vec2::new(13.0, -33.6), Vec2::new(2.2, 1.1)),
        (Vec2::new(30.4, 13.0), Vec2::new(1.1, 1.9)),
        (Vec2::new(-33.6, -14.0), Vec2::new(1.1, 2.2)),
    ] {
        solid(center, half_size);
    }
    for x in [-6.4, 6.4] {
        for z in [-4.6, 3.8] {
            solid(Vec2::new(x, z), Vec2::new(1.2, 0.7));
        }
    }
    let rail_center = (landing.back_z + landing.ramp_end_z) / 2.0;
    let rail_length = landing.ramp_end_z - landing.back_z;
    for x in [-landing.half_width, landing.half_width] {
        solid(
            Vec2::new(x, rail_center),
            Vec2::new(0.08, rail_length / 2.0),
        );
    }
    solid(
        Vec2::new(0.0, landing.back_z),
        Vec2::new(landing.half_width, 0.08),
    );
    let footprints = [
        Vec2::new(0.442, 0.470),
        Vec2::new(0.485, 0.470),
        Vec2::new(0.442, 0.545),
        Vec2::new(0.51, 0.51),
        Vec2::new(0.442, 0.8),
    ];
    for (i, x) in [-12.0, 0.0, 12.0].into_iter().enumerate() {
        solid(Vec2::new(x, -21.0), footprints[i] * 8.4);
        solid(Vec2::new(x, 21.0), footprints[i + 1] * 8.4);
    }
    for (side, offset) in [(-21.0, 2), (21.0, 3)] {
        for (i, z) in [-12.0, 0.0, 12.0].into_iter().enumerate() {
            solid(
                Vec2::new(side, z),
                (footprints[(i + offset) % footprints.len()] * 8.4).yx(),
            );
        }
    }
    for (x, z) in [(-8.6, -8.3), (8.6, -8.3), (-8.6, 8.3), (8.6, 8.3)] {
        solid(Vec2::new(x, z), Vec2::splat(0.28));
    }
    for x in [-8.4, 8.4] {
        solid(Vec2::new(x, 0.0), Vec2::splat(0.2));
    }
    for (x, z) in [(-3.4, 8.2), (2.0, 8.2)] {
        solid(Vec2::new(x + 0.6, z - 0.3), Vec2::new(0.6, 0.3));
    }
    solid(Vec2::new(0.0, 8.8), Vec2::new(0.45, 0.15));
    (area, AreaObstacles(obstacles), Terrain(vec![landing]))
}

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
