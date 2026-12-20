//! Data for the market scene.

use crate::{AreaObstacle, AreaObstacles, Interactable, Interaction, PlayableArea, Terrain};
use bevy::prelude::*;

mod layout;
pub use layout::{
    MarketLayout, MarketShop, MarketVehicle, RAIL_HALF_THICKNESS, SHOP_SCALE, STALL_HALF_SIZE,
    ShopKind, VehicleKind, market_layout,
};

pub const AREA_HALF_SIZE: f32 = 38.0;
pub const PLAYER_SPAWN: Vec3 = Vec3::new(0.0, 0., 1.0);

/// The walkable area and collision geometry of the market.
pub fn geometry() -> (PlayableArea, AreaObstacles, Terrain) {
    let area = PlayableArea {
        half_size: Vec3::splat(AREA_HALF_SIZE),
        ..default()
    };
    let layout = market_layout();
    let landing = layout.landing;
    let mut obstacles = Vec::new();
    let mut solid = |base: Vec3, half_size: Vec3| {
        obstacles.push(AreaObstacle::axis_aligned(
            base + Vec3::Y * half_size.y,
            half_size,
        ));
    };
    for vehicle in &layout.vehicles {
        solid(vehicle.position, vehicle.half_size);
    }
    for position in &layout.stalls {
        solid(*position, STALL_HALF_SIZE);
    }
    let rail_center = (landing.back_z + landing.ramp_end_z) / 2.0;
    let rail_length = landing.ramp_end_z - landing.back_z;
    for x in [-landing.half_width, landing.half_width] {
        solid(
            Vec3::new(x, 0., rail_center),
            Vec3::new(RAIL_HALF_THICKNESS, 1., rail_length / 2.0),
        );
    }
    solid(
        Vec3::new(0.0, 0., landing.back_z),
        Vec3::new(landing.half_width, 1., RAIL_HALF_THICKNESS),
    );
    for shop in &layout.shops {
        solid(shop.position, shop.footprint());
    }
    for position in &layout.trees {
        solid(*position, Vec3::new(0.28, 2., 0.28));
    }
    for position in &layout.lamps {
        solid(*position, Vec3::new(0.2, 2., 0.2));
    }
    for position in &layout.benches {
        solid(
            *position + Vec3::new(0.6, 0., -0.3),
            Vec3::new(0.6, 0.5, 0.3),
        );
    }
    solid(layout.sign, Vec3::new(0.45, 0.8, 0.15));
    (area, AreaObstacles(obstacles), Terrain(vec![landing]))
}

/// A market target's shared gameplay and presentation identity.
pub struct MarketTarget {
    pub position: Vec3,
    pub resident: bool,
    pub interactable: Interactable,
}

/// Definitions used to create authoritative targets and their client views.
pub fn targets() -> Vec<MarketTarget> {
    let definitions: [(Vec3, bool, Option<&str>, &[&str]); 4] = [
        (
            Vec3::new(3.0, 0., 3.0),
            true,
            Some("Mara"),
            &[
                "Welcome to the market! There's always something happening here.",
                "Residents gather here to trade and share news.",
                "Take your time exploring the neighborhood.",
            ],
        ),
        (
            Vec3::new(-4.0, 0., 3.0),
            true,
            Some("Alex"),
            &["Have a look around. The neighborhood is yours to explore."],
        ),
        (
            Vec3::new(0.0, 0., 5.0),
            false,
            None,
            &["A community notice board. Local announcements will appear here."],
        ),
        (
            Vec3::new(5.0, 0., 0.0),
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
