//! Perimeter streets, pedestrian paths, crossings, and parked vehicles.
use super::{box_mesh, model, solid};
use crate::assets::MarketAssets;
use bevy::prelude::*;
use civic_game::AreaObstacles;

// Car Kit models are roughly 2.6 source units long; this makes a sedan about
// 3.7 units long and its roof comparable to the height of the player.
const CAR_SCALE: f32 = 1.45;
const ROAD_CENTER: f32 = 32.0;
const ROAD_WIDTH: f32 = 7.0;

pub(super) fn build(
    commands: &mut Commands,
    assets: &MarketAssets,
    obstacles: &mut AreaObstacles,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let asphalt = materials.add(Color::srgb(0.22, 0.25, 0.27));
    let pavement = materials.add(Color::srgb(0.62, 0.61, 0.56));
    let paint = materials.add(Color::srgb(0.88, 0.85, 0.73));

    for side in [-1.0, 1.0] {
        let center = side * ROAD_CENTER;
        for (position, size) in [
            (
                Vec3::new(0.0, 0.01, center),
                Vec3::new(71.0, 0.02, ROAD_WIDTH),
            ),
            (
                Vec3::new(center, 0.01, 0.0),
                Vec3::new(ROAD_WIDTH, 0.02, 71.0),
            ),
        ] {
            box_mesh(commands, meshes, &asphalt, position, size);
        }
        for offset in [27.25, 36.75] {
            let offset = side * offset;
            for (position, size) in [
                (Vec3::new(0.0, 0.01, offset), Vec3::new(76.0, 0.02, 2.5)),
                (Vec3::new(offset, 0.01, 0.0), Vec3::new(2.5, 0.02, 76.0)),
            ] {
                box_mesh(commands, meshes, &pavement, position, size);
            }
        }
        // Leave the center clear for a pedestrian crossing on each side.
        for step in -6..=6 {
            if step == 0 {
                continue;
            }
            let along = step as f32 * 4.5;
            for (position, size) in [
                (Vec3::new(along, 0.025, center), Vec3::new(2.0, 0.01, 0.12)),
                (Vec3::new(center, 0.025, along), Vec3::new(0.12, 0.01, 2.0)),
            ] {
                box_mesh(commands, meshes, &paint, position, size);
            }
        }
        for stripe in -3..=3 {
            let across = center + stripe as f32 * 0.9;
            for (position, size) in [
                (Vec3::new(0.0, 0.025, across), Vec3::new(2.4, 0.01, 0.45)),
                (Vec3::new(across, 0.025, 0.0), Vec3::new(0.45, 0.01, 2.4)),
            ] {
                box_mesh(commands, meshes, &paint, position, size);
            }
        }
    }

    for (asset, position, yaw, half_size) in [
        (
            &assets.sedan,
            Vec2::new(-16.0, -30.4),
            std::f32::consts::FRAC_PI_2,
            Vec2::new(1.9, 1.1),
        ),
        (
            &assets.van,
            Vec2::new(13.0, -33.6),
            -std::f32::consts::FRAC_PI_2,
            Vec2::new(2.2, 1.1),
        ),
        (
            &assets.sedan,
            Vec2::new(30.4, 13.0),
            0.0,
            Vec2::new(1.1, 1.9),
        ),
        (
            &assets.van,
            Vec2::new(-33.6, -14.0),
            std::f32::consts::PI,
            Vec2::new(1.1, 2.2),
        ),
    ] {
        model(
            commands,
            asset,
            Vec3::new(position.x, 0.03, position.y),
            CAR_SCALE,
            yaw,
        );
        solid(obstacles, position, half_size);
    }
}
