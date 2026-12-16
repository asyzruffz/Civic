//! Perimeter streets, pedestrian paths, crossings, and parked vehicles.
use super::surfaces::{GroundPlan, Rect, Surface};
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
    ground: &mut GroundPlan,
) {
    let paint = materials.add(Color::srgb(0.88, 0.85, 0.73));

    for side in [-1.0, 1.0] {
        let center = side * ROAD_CENTER;
        for (position, size) in [
            (Vec2::new(0.0, center), Vec2::new(71.0, ROAD_WIDTH)),
            (Vec2::new(center, 0.0), Vec2::new(ROAD_WIDTH, 71.0)),
        ] {
            ground.add(
                Rect::new(position - size / 2.0, position + size / 2.0),
                Surface::Road,
            );
        }
        for offset in [27.25, 36.75] {
            let offset = side * offset;
            let length = if offset.abs() < 30.0 { 52.0 } else { 76.0 };
            for (position, size) in [
                (Vec2::new(0.0, offset), Vec2::new(length, 2.5)),
                (Vec2::new(offset, 0.0), Vec2::new(2.5, length)),
            ] {
                ground.add(
                    Rect::new(position - size / 2.0, position + size / 2.0),
                    Surface::Walkway,
                );
            }
        }
        for other in [-27.25, 27.25] {
            let center = Vec2::new(side * 27.25, other);
            ground.add(
                Rect::new(center - Vec2::splat(1.25), center + Vec2::splat(1.25)),
                Surface::Walkway,
            );
        }
        // Lanes between the buildings join the inner and outer sidewalks.
        for along in [-6.0, 6.0] {
            for (position, size) in [
                (Vec2::new(along, side * 20.0), Vec2::new(2.5, 15.0)),
                (Vec2::new(side * 20.0, along), Vec2::new(15.0, 2.5)),
                (Vec2::new(along, side * 10.5), Vec2::new(2.5, 5.0)),
                (Vec2::new(side * 10.5, along), Vec2::new(5.0, 2.5)),
            ] {
                ground.add(
                    Rect::new(position - size / 2.0, position + size / 2.0),
                    Surface::Walkway,
                );
            }
        }
        // Leave the center clear for a pedestrian crossing on each side.
        for step in -6..=6 {
            if step == 0 {
                continue;
            }
            let along = step as f32 * 4.5;
            for (position, size) in [
                (Vec3::new(along, 0.006, center), Vec3::new(2.0, 0.01, 0.12)),
                (Vec3::new(center, 0.006, along), Vec3::new(0.12, 0.01, 2.0)),
            ] {
                box_mesh(commands, meshes, &paint, position, size);
            }
        }
        for stripe in -3..=3 {
            let across = center + stripe as f32 * 0.9;
            for (position, size) in [
                (Vec3::new(0.0, 0.006, across), Vec3::new(2.4, 0.01, 0.45)),
                (Vec3::new(across, 0.006, 0.0), Vec3::new(0.45, 0.01, 2.4)),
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
            Vec3::new(position.x, 0.01, position.y),
            CAR_SCALE,
            yaw,
        );
        solid(obstacles, position, half_size);
    }
}
