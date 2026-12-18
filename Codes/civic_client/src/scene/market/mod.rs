//! Market courtyard assembly and its shared walking surfaces.
use super::SandboxEntity;
use crate::{assets::MarketAssets, camera::CameraOccluder};
use bevy::prelude::*;
use civic_game::{AreaObstacle, AreaObstacles, PlayableArea, RaisedLanding, Terrain};

mod streets;
mod surfaces;
use surfaces::{GroundPlan, Rect, Surface};

type Model = Handle<bevy::world_serialization::WorldAsset>;

// Door frames in these city kits are about 0.27 source units high. At this
// scale their 2.27-unit openings fit the roughly 1.81-unit player character.
const SHOP_SCALE: f32 = 8.4;
const SHOP_SPACING: f32 = 12.0;
const SHOP_RING: f32 = 21.0;
#[cfg(test)]
const AREA_HALF_SIZE: f32 = civic_game::AREA_HALF_SIZE;

fn model(commands: &mut Commands, asset: &Model, position: Vec3, scale: f32, yaw: f32) -> Entity {
    commands
        .spawn((
            SandboxEntity,
            WorldAssetRoot(asset.clone()),
            Transform::from_translation(position)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
        ))
        .id()
}

fn box_mesh(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
) {
    commands.spawn((
        SandboxEntity,
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(position),
    ));
}

fn solid(obstacles: &mut AreaObstacles, center: Vec2, half_size: Vec2) {
    obstacles.0.push(AreaObstacle { center, half_size });
}

fn shop(
    commands: &mut Commands,
    obstacles: &mut AreaObstacles,
    asset: &Model,
    source_half_size: Vec2,
    source_height: f32,
    door: Vec2,
    position: Vec2,
    yaw: f32,
    sideways: bool,
    ground: &mut GroundPlan,
) {
    let building = model(
        commands,
        asset,
        Vec3::new(position.x, 0.0, position.y),
        SHOP_SCALE,
        yaw,
    );
    let footprint = source_half_size * SHOP_SCALE;
    let footprint = if sideways { footprint.yx() } else { footprint };
    solid(obstacles, position, footprint);
    let (sin, cos) = yaw.sin_cos();
    let door = position
        + Vec2::new(cos * door.x + sin * door.y, -sin * door.x + cos * door.y) * SHOP_SCALE;
    let near_sidewalk = if sideways {
        Vec2::new(position.x.signum() * 13.0, door.y)
    } else {
        Vec2::new(door.x, position.y.signum() * 13.0)
    };
    let padding = if sideways {
        Vec2::new(0.0, 1.1)
    } else {
        Vec2::new(1.1, 0.0)
    };
    ground.add(
        Rect::new(
            door.min(near_sidewalk) - padding,
            door.max(near_sidewalk) + padding,
        ),
        Surface::Walkway,
    );
    commands.entity(building).insert(CameraOccluder {
        half_size: Vec3::new(footprint.x, source_height * SHOP_SCALE / 2.0, footprint.y),
    });
}

pub(super) fn build(
    commands: &mut Commands,
    area: &PlayableArea,
    assets: &MarketAssets,
    obstacles: &mut AreaObstacles,
    terrain: &mut Terrain,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    obstacles.0.clear();
    terrain.0.clear();
    let grass = materials.add(Color::srgb(0.42, 0.56, 0.35));
    let stone = materials.add(Color::srgb(0.72, 0.69, 0.60));
    let asphalt = materials.add(Color::srgb(0.22, 0.25, 0.27));
    let pavement = materials.add(Color::srgb(0.62, 0.61, 0.56));
    let tile_a = materials.add(Color::srgb(0.74, 0.71, 0.63));
    let tile_b = materials.add(Color::srgb(0.70, 0.68, 0.60));
    let wood = materials.add(Color::srgb(0.39, 0.25, 0.16));
    let wood_light = materials.add(Color::srgb(0.63, 0.44, 0.27));
    let produce = materials.add(Color::srgb(0.72, 0.28, 0.16));
    box_mesh(
        commands,
        meshes,
        &grass,
        Vec3::new(0.0, -0.20, 0.0),
        Vec3::new(area.half_size.x * 2.0, 0.32, area.half_size.y * 2.0),
    );
    let mut ground = GroundPlan::default();
    streets::build(commands, assets, obstacles, meshes, materials, &mut ground);
    // The inner sidewalks form a ring around the market and meet the shop paths.
    for offset in [-13.0, 13.0] {
        for (position, size) in [
            (Vec2::new(0.0, offset), Vec2::new(29.5, 3.5)),
            (Vec2::new(offset, 0.0), Vec2::new(3.5, 29.5)),
        ] {
            ground.add(
                Rect::new(position - size / 2.0, position + size / 2.0),
                Surface::Walkway,
            );
        }
    }
    ground.add(
        Rect::new(Vec2::splat(-8.0), Vec2::splat(8.0)),
        Surface::Walkway,
    );
    for x in -4..4 {
        for z in -4..4 {
            let center = Vec2::new(x as f32 * 2.0 + 1.0, z as f32 * 2.0 + 1.0);
            ground.add(
                Rect::new(center - Vec2::splat(0.975), center + Vec2::splat(0.975)),
                if (x + z) % 2 == 0 {
                    Surface::TileA
                } else {
                    Surface::TileB
                },
            );
        }
    }
    // The landing and ramp meet bare ground without intersecting a flat slab.
    ground.cutout(Rect::new(Vec2::new(-2.6, -9.0), Vec2::new(2.6, -3.0)));
    for (position, size) in [
        (
            Vec3::new(0.0, 0.16, -area.half_size.y),
            Vec3::new(area.half_size.x * 2.0, 0.32, 0.22),
        ),
        (
            Vec3::new(0.0, 0.16, area.half_size.y),
            Vec3::new(area.half_size.x * 2.0, 0.32, 0.22),
        ),
        (
            Vec3::new(-area.half_size.x, 0.16, 0.0),
            Vec3::new(0.22, 0.32, area.half_size.y * 2.0),
        ),
        (
            Vec3::new(area.half_size.x, 0.16, 0.0),
            Vec3::new(0.22, 0.32, area.half_size.y * 2.0),
        ),
    ] {
        box_mesh(commands, meshes, &stone, position, size);
    }

    // Four vendor counters frame a clear central route to the raised performance area.
    for x in [-6.4, 6.4] {
        for z in [-4.6, 3.8] {
            let center = Vec2::new(x, z);
            box_mesh(
                commands,
                meshes,
                &wood,
                Vec3::new(x, 0.48, z),
                Vec3::new(2.2, 0.90, 1.25),
            );
            box_mesh(
                commands,
                meshes,
                &wood_light,
                Vec3::new(x, 0.96, z),
                Vec3::new(2.4, 0.12, 1.4),
            );
            for offset in [-0.65, 0.0, 0.65] {
                box_mesh(
                    commands,
                    meshes,
                    &produce,
                    Vec3::new(x + offset, 1.10, z),
                    Vec3::new(0.42, 0.18, 0.52),
                );
            }
            model(commands, &assets.parasol, Vec3::new(x, 0.05, z), 5.3, 0.0);
            solid(obstacles, center, Vec2::new(1.2, 0.7));
        }
    }
    raised_stage(commands, meshes, &stone, &wood_light, obstacles, terrain);

    // Separate footprints leave walkable lanes between and behind the shops.
    let shops = [
        (
            &assets.shop_corner,
            Vec2::new(0.442, 0.470),
            1.293,
            Vec2::new(0.022, -0.33),
        ),
        (
            &assets.shop_front,
            Vec2::new(0.485, 0.470),
            1.293,
            Vec2::new(-0.135, 0.05),
        ),
        (
            &assets.shop_low,
            Vec2::new(0.442, 0.545),
            0.893,
            Vec2::new(-0.178, -0.275),
        ),
        (
            &assets.townhouse,
            Vec2::new(0.51, 0.51),
            1.14,
            Vec2::new(-0.14, -0.46),
        ),
        (
            &assets.workshop,
            Vec2::new(0.442, 0.8),
            1.41,
            Vec2::new(-0.31, -0.6),
        ),
    ];
    for (i, x) in [-SHOP_SPACING, 0.0, SHOP_SPACING].into_iter().enumerate() {
        let (asset, footprint, height, door) = shops[i % shops.len()];
        shop(
            commands,
            obstacles,
            asset,
            footprint,
            height,
            door,
            Vec2::new(x, -SHOP_RING),
            std::f32::consts::PI,
            false,
            &mut ground,
        );
        let (asset, footprint, height, door) = shops[(i + 1) % shops.len()];
        shop(
            commands,
            obstacles,
            asset,
            footprint,
            height,
            door,
            Vec2::new(x, SHOP_RING),
            0.0,
            false,
            &mut ground,
        );
    }
    for (side, yaw, variant_offset) in [
        (-SHOP_RING, -std::f32::consts::FRAC_PI_2, 2),
        (SHOP_RING, std::f32::consts::FRAC_PI_2, 3),
    ] {
        for (i, z) in [-SHOP_SPACING, 0.0, SHOP_SPACING].into_iter().enumerate() {
            let (asset, footprint, height, door) = shops[(i + variant_offset) % shops.len()];
            shop(
                commands,
                obstacles,
                asset,
                footprint,
                height,
                door,
                Vec2::new(side, z),
                yaw,
                true,
                &mut ground,
            );
        }
    }
    ground.spawn(
        commands,
        meshes,
        &[
            (Surface::Road, asphalt),
            (Surface::Walkway, pavement),
            (Surface::TileA, tile_a),
            (Surface::TileB, tile_b),
        ],
    );
    for (x, z) in [(-8.6, -8.3), (8.6, -8.3), (-8.6, 8.3), (8.6, 8.3)] {
        model(commands, &assets.tree, Vec3::new(x, 0.0, z), 2.1, 0.0);
        solid(obstacles, Vec2::new(x, z), Vec2::splat(0.28));
    }
    for x in [-8.4, 8.4] {
        model(
            commands,
            &assets.lamp,
            Vec3::new(x, 0.0, 0.0),
            4.0,
            if x < 0.0 { 0.0 } else { std::f32::consts::PI },
        );
        solid(obstacles, Vec2::new(x, 0.0), Vec2::splat(0.2));
    }
    for (x, z) in [(-3.4, 8.2), (2.0, 8.2)] {
        model(commands, &assets.bench, Vec3::new(x, 0.05, z), 3.0, 0.0);
        // The source bench uses an offset origin rather than a centered pivot.
        solid(obstacles, Vec2::new(x + 0.6, z - 0.3), Vec2::new(0.6, 0.3));
    }
    model(
        commands,
        &assets.sign,
        Vec3::new(0.0, 0.05, 8.8),
        3.0,
        std::f32::consts::PI,
    );
    solid(obstacles, Vec2::new(0.0, 8.8), Vec2::new(0.45, 0.15));
}

fn raised_stage(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    stone: &Handle<StandardMaterial>,
    wood: &Handle<StandardMaterial>,
    obstacles: &mut AreaObstacles,
    terrain: &mut Terrain,
) {
    let landing = RaisedLanding {
        half_width: 2.6,
        back_z: -9.0,
        platform_front_z: -6.0,
        ramp_end_z: -3.0,
        height: 0.9,
    };
    terrain.0.push(landing);
    let stage_depth = landing.platform_front_z - landing.back_z;
    box_mesh(
        commands,
        meshes,
        stone,
        Vec3::new(
            0.0,
            landing.height / 2.0,
            (landing.back_z + landing.platform_front_z) / 2.0,
        ),
        Vec3::new(landing.half_width * 2.0, landing.height, stage_depth),
    );
    let run = landing.ramp_end_z - landing.platform_front_z;
    let angle = (landing.height / run).atan();
    let midpoint = Vec3::new(
        0.0,
        landing.height / 2.0,
        (landing.platform_front_z + landing.ramp_end_z) / 2.0,
    );
    let thickness = 0.12;
    let normal = Quat::from_rotation_x(angle) * Vec3::Y;
    commands.spawn((
        SandboxEntity,
        Mesh3d(meshes.add(Cuboid::new(
            landing.half_width * 2.0,
            thickness,
            run / angle.cos(),
        ))),
        MeshMaterial3d(stone.clone()),
        Transform::from_translation(midpoint - normal * (thickness / 2.0))
            .with_rotation(Quat::from_rotation_x(angle)),
    ));
    // Low edge rails define the approach and keep elevated side edges solid.
    let rail_center_z = (landing.back_z + landing.ramp_end_z) / 2.0;
    let rail_length = landing.ramp_end_z - landing.back_z;
    for x in [-landing.half_width, landing.half_width] {
        box_mesh(
            commands,
            meshes,
            wood,
            Vec3::new(x, 0.52, rail_center_z),
            Vec3::new(0.16, 1.04, rail_length),
        );
        solid(
            obstacles,
            Vec2::new(x, rail_center_z),
            Vec2::new(0.08, rail_length / 2.0),
        );
    }
    box_mesh(
        commands,
        meshes,
        wood,
        Vec3::new(0.0, 1.12, landing.back_z),
        Vec3::new(landing.half_width * 2.0, 0.45, 0.16),
    );
    solid(
        obstacles,
        Vec2::new(0.0, landing.back_z),
        Vec2::new(landing.half_width, 0.08),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use civic_game::{Character, MoveIntent, Position, SimulationPlugin};
    use std::time::Duration;

    fn setup_stage(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut obstacles: ResMut<AreaObstacles>,
        mut terrain: ResMut<Terrain>,
    ) {
        let material = materials.add(StandardMaterial::default());
        raised_stage(
            &mut commands,
            &mut meshes,
            &material,
            &material,
            &mut obstacles,
            &mut terrain,
        );
    }

    fn setup_market(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut obstacles: ResMut<AreaObstacles>,
        mut terrain: ResMut<Terrain>,
    ) {
        let area = PlayableArea {
            half_size: Vec2::splat(AREA_HALF_SIZE),
            ..default()
        };
        let assets = MarketAssets {
            shop_corner: default(),
            shop_front: default(),
            shop_low: default(),
            workshop: default(),
            townhouse: default(),
            sedan: default(),
            van: default(),
            parasol: default(),
            lamp: default(),
            bench: default(),
            tree: default(),
            sign: default(),
        };
        build(
            &mut commands,
            &area,
            &assets,
            &mut obstacles,
            &mut terrain,
            &mut meshes,
            &mut materials,
        );
    }

    #[test]
    fn shared_collision_geometry_matches_market_scene() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<AreaObstacles>()
            .init_resource::<Terrain>()
            .add_systems(Startup, setup_market);
        app.world_mut().run_schedule(Startup);
        let (_, expected, terrain) = civic_game::market_geometry();
        let actual = &app.world().resource::<AreaObstacles>().0;
        assert_eq!(actual.len(), expected.0.len());
        for (visual, shared) in actual.iter().zip(&expected.0) {
            assert_eq!(visual.center, shared.center);
            assert_eq!(visual.half_size, shared.half_size);
        }
        for position in [Vec2::ZERO, Vec2::new(0.0, -4.5), Vec2::new(0.0, -7.0)] {
            assert_eq!(
                app.world().resource::<Terrain>().height_at(position),
                terrain.height_at(position)
            );
        }
    }

    #[test]
    fn shops_have_solid_footprints_and_connected_rear_streets() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(Time::<Fixed>::from_seconds(0.1))
            .insert_resource(PlayableArea {
                half_size: Vec2::splat(AREA_HALF_SIZE),
                ..default()
            })
            .add_plugins(SimulationPlugin)
            .add_systems(Startup, setup_market);
        app.world_mut().run_schedule(Startup);
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));
        let player = app
            .world_mut()
            .spawn((
                Character,
                Position(Vec2::new(5.5, -12.0)),
                MoveIntent(-Vec2::Y),
            ))
            .id();

        for _ in 0..49 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().get::<Position>(player).unwrap().0.y < -29.0);
        app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = -Vec2::X;
        for _ in 0..32 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().get::<Position>(player).unwrap().0.x < -5.5);
        app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec2::Y;
        for _ in 0..49 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().get::<Position>(player).unwrap().0.y > -12.1);

        app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec2::new(0.0, -12.0);
        app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = -Vec2::Y;
        for _ in 0..30 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let stopped = app.world().get::<Position>(player).unwrap().0;
        assert!(stopped.y > -16.5 && stopped.y < -15.5);

        app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec2::new(0.0, -27.0);
        for _ in 0..26 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().get::<Position>(player).unwrap().0.y < -36.0);

        app.world_mut().get_mut::<Position>(player).unwrap().0 = Vec2::new(-16.0, -27.0);
        for _ in 0..20 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let stopped_at_car = app.world().get::<Position>(player).unwrap().0;
        assert!(stopped_at_car.y > -29.0 && stopped_at_car.y < -28.0);
    }

    #[test]
    fn ground_surfaces_connect_and_do_not_overlap() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<AreaObstacles>()
            .init_resource::<Terrain>()
            .add_systems(Startup, setup_market);
        app.world_mut().run_schedule(Startup);
        let mut query = app.world_mut().query::<&surfaces::GroundSurface>();
        let rects: Vec<_> = query.iter(app.world()).map(|surface| surface.0).collect();
        for (i, a) in rects.iter().enumerate() {
            for b in &rects[i + 1..] {
                assert!(
                    a.max.x <= b.min.x
                        || b.max.x <= a.min.x
                        || a.max.y <= b.min.y
                        || b.max.y <= a.min.y
                );
            }
        }
        for point in [
            Vec2::new(6.0, -10.5),  // courtyard approach
            Vec2::new(6.0, -20.0),  // lane between buildings
            Vec2::new(0.0, -27.25), // outer sidewalk
            Vec2::new(0.0, -32.0),  // pedestrian crossing
            Vec2::new(1.0, -15.0),  // shop entrance approach
        ] {
            assert!(
                rects
                    .iter()
                    .any(|rect| point.cmpge(rect.min).all() && point.cmple(rect.max).all()),
                "missing ground at {point}"
            );
        }
        let ramp = Vec2::new(0.0, -4.5);
        assert!(
            !rects
                .iter()
                .any(|rect| ramp.cmpgt(rect.min).all() && ramp.cmplt(rect.max).all())
        );
    }

    #[test]
    fn player_can_walk_up_and_down_the_market_ramp() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .insert_resource(Time::<Fixed>::from_seconds(0.1))
            .add_plugins(SimulationPlugin)
            .add_systems(Startup, setup_stage);
        app.world_mut().run_schedule(Startup);
        let player = app
            .world_mut()
            .spawn((Character, MoveIntent(-Vec2::Y)))
            .id();
        app.world_mut()
            .resource_mut::<Time<Fixed>>()
            .advance_by(Duration::from_millis(100));

        for _ in 0..13 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let on_ramp = app.world().get::<Position>(player).unwrap().0;
        let height = app.world().resource::<Terrain>().height_at(on_ramp);
        assert!(height > 0.0 && height < 0.9);

        for _ in 0..7 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let on_landing = app.world().get::<Position>(player).unwrap().0;
        assert!((app.world().resource::<Terrain>().height_at(on_landing) - 0.9).abs() < 0.001);
        app.world_mut().get_mut::<MoveIntent>(player).unwrap().0 = Vec2::Y;
        for _ in 0..20 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        let returned = app.world().get::<Position>(player).unwrap().0;
        assert!(returned.length() < 0.001);
        assert_eq!(app.world().resource::<Terrain>().height_at(returned), 0.0);
    }
}
