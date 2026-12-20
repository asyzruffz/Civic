//! Authored market placements shared by simulation and presentation.

use crate::RaisedLanding;
use bevy::prelude::*;

// Door frames in these city kits are about 0.27 source units high. At this
// scale their 2.27-unit openings fit the roughly 1.81-unit player character.
pub const SHOP_SCALE: f32 = 8.4;
pub const STALL_HALF_SIZE: Vec3 = Vec3::new(1.2, 0.55, 0.7);
pub const RAIL_HALF_THICKNESS: f32 = 0.08;

#[derive(Clone, Copy)]
pub enum ShopKind {
    Corner,
    Front,
    Low,
    Townhouse,
    Workshop,
}

#[derive(Clone, Copy)]
pub struct MarketShop {
    pub kind: ShopKind,
    pub position: Vec3,
    pub yaw: f32,
    pub sideways: bool,
    pub source_half_size: Vec3,
    pub source_height: f32,
    pub door: Vec3,
}

impl MarketShop {
    pub fn footprint(&self) -> Vec3 {
        let mut size = self.source_half_size * SHOP_SCALE;
        size.y = self.source_height * SHOP_SCALE * 0.5;
        if self.sideways { size.zyx() } else { size }
    }
}

#[derive(Clone, Copy)]
pub enum VehicleKind {
    Sedan,
    Van,
}

#[derive(Clone, Copy)]
pub struct MarketVehicle {
    pub kind: VehicleKind,
    pub position: Vec3,
    pub yaw: f32,
    pub half_size: Vec3,
}

pub struct MarketLayout {
    pub landing: RaisedLanding,
    pub stalls: Vec<Vec3>,
    pub shops: Vec<MarketShop>,
    pub vehicles: Vec<MarketVehicle>,
    pub trees: Vec<Vec3>,
    pub lamps: Vec<Vec3>,
    pub benches: Vec<Vec3>,
    pub sign: Vec3,
}

pub fn market_layout() -> MarketLayout {
    let specs = [
        (
            ShopKind::Corner,
            Vec3::new(0.442, 0., 0.470),
            1.293,
            Vec3::new(0.022, 0., -0.33),
        ),
        (
            ShopKind::Front,
            Vec3::new(0.485, 0., 0.470),
            1.293,
            Vec3::new(-0.135, 0., 0.05),
        ),
        (
            ShopKind::Low,
            Vec3::new(0.442, 0., 0.545),
            0.893,
            Vec3::new(-0.178, 0., -0.275),
        ),
        (
            ShopKind::Townhouse,
            Vec3::new(0.51, 0., 0.51),
            1.14,
            Vec3::new(-0.14, 0., -0.46),
        ),
        (
            ShopKind::Workshop,
            Vec3::new(0.442, 0., 0.8),
            1.41,
            Vec3::new(-0.31, 0., -0.6),
        ),
    ];
    let mut shops = Vec::new();
    let mut add_shop = |index: usize, position: Vec3, yaw: f32, sideways: bool| {
        let (kind, source_half_size, source_height, door) = specs[index % specs.len()];
        shops.push(MarketShop {
            kind,
            position,
            yaw,
            sideways,
            source_half_size,
            source_height,
            door,
        });
    };
    for (i, x) in [-12.0, 0.0, 12.0].into_iter().enumerate() {
        add_shop(i, Vec3::new(x, 0., -21.0), std::f32::consts::PI, false);
        add_shop(i + 1, Vec3::new(x, 0., 21.0), 0.0, false);
    }
    for (side, yaw, offset) in [
        (-21.0, -std::f32::consts::FRAC_PI_2, 2),
        (21.0, std::f32::consts::FRAC_PI_2, 3),
    ] {
        for (i, z) in [-12.0, 0.0, 12.0].into_iter().enumerate() {
            add_shop(i + offset, Vec3::new(side, 0., z), yaw, true);
        }
    }
    MarketLayout {
        landing: RaisedLanding {
            half_width: 2.6,
            back_z: -9.0,
            platform_front_z: -6.0,
            ramp_end_z: -3.0,
            height: 0.9,
        },
        stalls: [-6.4, 6.4]
            .into_iter()
            .flat_map(|x| [-4.6, 3.8].into_iter().map(move |z| Vec3::new(x, 0., z)))
            .collect(),
        shops,
        vehicles: vec![
            MarketVehicle {
                kind: VehicleKind::Sedan,
                position: Vec3::new(-16.0, 0., -30.4),
                yaw: std::f32::consts::FRAC_PI_2,
                half_size: Vec3::new(1.9, 0.85, 1.1),
            },
            MarketVehicle {
                kind: VehicleKind::Van,
                position: Vec3::new(13.0, 0., -33.6),
                yaw: -std::f32::consts::FRAC_PI_2,
                half_size: Vec3::new(2.2, 1.3, 1.1),
            },
            MarketVehicle {
                kind: VehicleKind::Sedan,
                position: Vec3::new(30.4, 0., 13.0),
                yaw: 0.0,
                half_size: Vec3::new(1.1, 0.85, 1.9),
            },
            MarketVehicle {
                kind: VehicleKind::Van,
                position: Vec3::new(-33.6, 0., -14.0),
                yaw: std::f32::consts::PI,
                half_size: Vec3::new(1.1, 1.3, 2.2),
            },
        ],
        trees: [(-8.6, -8.3), (8.6, -8.3), (-8.6, 8.3), (8.6, 8.3)]
            .into_iter()
            .map(|(x, z)| Vec3::new(x, 0., z))
            .collect(),
        lamps: [-8.4, 8.4]
            .into_iter()
            .map(|x| Vec3::new(x, 0., 0.0))
            .collect(),
        benches: [(-3.4, 8.2), (2.0, 8.2)]
            .into_iter()
            .map(|(x, z)| Vec3::new(x, 0., z))
            .collect(),
        sign: Vec3::new(0.0, 0., 8.8),
    }
}
