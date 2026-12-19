//! Market courtyard assembly and its shared walking surfaces.

mod streets;
mod surfaces;

use super::SandboxEntity;
use crate::{assets::MarketAssets, camera::CameraOccluder};
use bevy::prelude::*;
use civic_game::{
    MarketShop, PlayableArea, RAIL_HALF_THICKNESS, RaisedLanding, SHOP_SCALE, STALL_HALF_SIZE,
    ShopKind, market_layout,
};
use surfaces::{GroundPlan, Rect, Surface};

type Model = Handle<bevy::world_serialization::WorldAsset>;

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

fn shop(commands: &mut Commands, asset: &Model, spec: &MarketShop, ground: &mut GroundPlan) {
    let MarketShop {
        position,
        yaw,
        sideways,
        source_height,
        door,
        ..
    } = *spec;
    let building = model(
        commands,
        asset,
        Vec3::new(position.x, 0.0, position.y),
        SHOP_SCALE,
        yaw,
    );
    let footprint = spec.footprint();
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
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let layout = market_layout();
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
    streets::build(
        commands,
        assets,
        &layout.vehicles,
        meshes,
        materials,
        &mut ground,
    );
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
    let landing = layout.landing;
    ground.cutout(Rect::new(
        Vec2::new(-landing.half_width, landing.back_z),
        Vec2::new(landing.half_width, landing.ramp_end_z),
    ));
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
    for &center in &layout.stalls {
        let (x, z) = (center.x, center.y);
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
            Vec3::new(STALL_HALF_SIZE.x * 2.0, 0.12, STALL_HALF_SIZE.y * 2.0),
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
    }
    raised_stage(commands, meshes, &stone, &wood_light, &landing);

    for spec in &layout.shops {
        let asset = match spec.kind {
            ShopKind::Corner => &assets.shop_corner,
            ShopKind::Front => &assets.shop_front,
            ShopKind::Low => &assets.shop_low,
            ShopKind::Townhouse => &assets.townhouse,
            ShopKind::Workshop => &assets.workshop,
        };
        shop(commands, asset, spec, &mut ground);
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
    for &position in &layout.trees {
        let (x, z) = (position.x, position.y);
        model(commands, &assets.tree, Vec3::new(x, 0.0, z), 2.1, 0.0);
    }
    for &position in &layout.lamps {
        let x = position.x;
        model(
            commands,
            &assets.lamp,
            Vec3::new(x, 0.0, position.y),
            4.0,
            if x < 0.0 { 0.0 } else { std::f32::consts::PI },
        );
    }
    for &position in &layout.benches {
        let (x, z) = (position.x, position.y);
        model(commands, &assets.bench, Vec3::new(x, 0.05, z), 3.0, 0.0);
    }
    model(
        commands,
        &assets.sign,
        Vec3::new(layout.sign.x, 0.05, layout.sign.y),
        3.0,
        std::f32::consts::PI,
    );
}

fn raised_stage(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    stone: &Handle<StandardMaterial>,
    wood: &Handle<StandardMaterial>,
    landing: &RaisedLanding,
) {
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
            Vec3::new(RAIL_HALF_THICKNESS * 2.0, 1.04, rail_length),
        );
    }
    box_mesh(
        commands,
        meshes,
        wood,
        Vec3::new(0.0, 1.12, landing.back_z),
        Vec3::new(landing.half_width * 2.0, 0.45, RAIL_HALF_THICKNESS * 2.0),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use civic_game::{
        AREA_HALF_SIZE, AreaObstacles, Character, MoveIntent, MovementPlugin, Position, Terrain,
    };
    use std::time::Duration;

    fn setup_stage(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut obstacles: ResMut<AreaObstacles>,
        mut terrain: ResMut<Terrain>,
    ) {
        let material = materials.add(StandardMaterial::default());
        let (_, shared_obstacles, shared_terrain) = civic_game::market_geometry();
        *obstacles = shared_obstacles;
        *terrain = shared_terrain;
        raised_stage(
            &mut commands,
            &mut meshes,
            &material,
            &material,
            &market_layout().landing,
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
        let (_, shared_obstacles, shared_terrain) = civic_game::market_geometry();
        *obstacles = shared_obstacles;
        *terrain = shared_terrain;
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
        build(&mut commands, &area, &assets, &mut meshes, &mut materials);
    }

    #[test]
    fn shared_placements_drive_visible_shops_and_vehicles() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<AreaObstacles>()
            .init_resource::<Terrain>()
            .add_systems(Startup, setup_market);
        app.world_mut().run_schedule(Startup);
        let mut query = app
            .world_mut()
            .query_filtered::<&Transform, With<WorldAssetRoot>>();
        let transforms: Vec<_> = query.iter(app.world()).copied().collect();
        let layout = market_layout();
        let obstacles = &app.world().resource::<AreaObstacles>().0;
        for (position, yaw, footprint) in layout
            .shops
            .iter()
            .map(|shop| (shop.position, shop.yaw, shop.footprint()))
            .chain(
                layout
                    .vehicles
                    .iter()
                    .map(|vehicle| (vehicle.position, vehicle.yaw, vehicle.half_size)),
            )
        {
            assert!(
                transforms
                    .iter()
                    .any(|transform| transform.translation.xz() == position
                        && transform.rotation.dot(Quat::from_rotation_y(yaw)).abs() > 0.9999),
                "missing visual at {position} with yaw {yaw}"
            );
            assert!(
                obstacles
                    .iter()
                    .any(|obstacle| obstacle.center == position && obstacle.half_size == footprint)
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
            .add_plugins(MovementPlugin)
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
            .add_plugins(MovementPlugin)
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
