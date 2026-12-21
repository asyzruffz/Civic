use bevy::prelude::*;
use civic_game::SceneLanding;

fn block(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    material: &Handle<StandardMaterial>,
    position: Vec3,
    size: Vec3,
    rotation: Quat,
) {
    parent.spawn((
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(position).with_rotation(rotation),
    ));
}

pub(super) fn landing(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    land: SceneLanding,
) {
    let stone = materials.add(Color::srgb(0.72, 0.69, 0.60));
    let run = land.ramp_end_z - land.platform_front_z;
    let angle = (land.height / run).atan();
    block(
        parent,
        meshes,
        &stone,
        Vec3::new(
            0.,
            land.height / 2.,
            (land.back_z + land.platform_front_z) / 2.,
        ),
        Vec3::new(
            land.half_width * 2.,
            land.height,
            land.platform_front_z - land.back_z,
        ),
        Quat::IDENTITY,
    );
    let normal = Quat::from_rotation_x(angle) * Vec3::Y;
    block(
        parent,
        meshes,
        &stone,
        Vec3::new(
            0.,
            land.height / 2.,
            (land.platform_front_z + land.ramp_end_z) / 2.,
        ) - normal * 0.06,
        Vec3::new(land.half_width * 2., 0.12, run / angle.cos()),
        Quat::from_rotation_x(angle),
    );
}

/// Decorative paving, anchored to its scene entity.
pub(super) fn ground(
    parent: &mut ChildSpawnerCommands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    kind: &str,
    bounds: Vec3,
) {
    let all = kind == "market.ground";
    let grass = materials.add(Color::srgb(0.42, 0.56, 0.35));
    let road = materials.add(Color::srgb(0.22, 0.25, 0.27));
    let paving = materials.add(Color::srgb(0.62, 0.61, 0.56));
    let paint = materials.add(Color::srgb(0.88, 0.85, 0.73));
    let stone = materials.add(Color::srgb(0.72, 0.69, 0.60));
    let tile = [
        materials.add(Color::srgb(0.74, 0.71, 0.63)),
        materials.add(Color::srgb(0.70, 0.68, 0.60)),
    ];
    if all || kind == "market.ground.grass" {
        block(
            parent,
            meshes,
            &grass,
            Vec3::new(0., -0.2, 0.),
            Vec3::new(bounds.x * 2., 0.32, bounds.z * 2.),
            Quat::IDENTITY,
        );
    }
    for side in [-1., 1.] {
        for (pos, size) in [
            (Vec3::new(0., -0.03, side * 32.), Vec3::new(71., 0.04, 7.)),
            (Vec3::new(side * 32., -0.03, 0.), Vec3::new(7., 0.04, 71.)),
            (Vec3::new(0., -0.02, side * 13.), Vec3::new(29.5, 0.04, 3.5)),
            (Vec3::new(side * 13., -0.02, 0.), Vec3::new(3.5, 0.04, 29.5)),
        ] {
            if all
                || if size.x == 7. || size.z == 7. {
                    kind == "market.ground.roads"
                } else {
                    kind == "market.ground.sidewalks"
                }
            {
                block(
                    parent,
                    meshes,
                    if size.x == 7. || size.z == 7. {
                        &road
                    } else {
                        &paving
                    },
                    pos,
                    size,
                    Quat::IDENTITY,
                );
            }
        }
        for offset in [27.25, 36.75] {
            let offset = side * offset;
            let length = if offset.abs() < 30. { 52. } else { 76. };
            for (pos, size) in [
                (Vec3::new(0., -0.01, offset), Vec3::new(length, 0.04, 2.5)),
                (Vec3::new(offset, -0.01, 0.), Vec3::new(2.5, 0.04, length)),
            ] {
                if all || kind == "market.ground.sidewalks" {
                    block(parent, meshes, &paving, pos, size, Quat::IDENTITY);
                }
            }
        }
        if all || kind == "market.ground.sidewalks" {
            for other in [-27.25, 27.25] {
                block(
                    parent,
                    meshes,
                    &paving,
                    Vec3::new(side * 27.25, -0.01, other),
                    Vec3::new(2.5, 0.04, 2.5),
                    Quat::IDENTITY,
                );
            }
        }
        for along in [-6., 6.] {
            for (pos, size) in [
                (
                    Vec3::new(along, -0.01, side * 20.),
                    Vec3::new(2.5, 0.04, 15.),
                ),
                (
                    Vec3::new(side * 20., -0.01, along),
                    Vec3::new(15., 0.04, 2.5),
                ),
                (
                    Vec3::new(along, -0.01, side * 10.5),
                    Vec3::new(2.5, 0.04, 5.),
                ),
                (
                    Vec3::new(side * 10.5, -0.01, along),
                    Vec3::new(5., 0.04, 2.5),
                ),
            ] {
                if all || kind == "market.ground.sidewalks" {
                    block(parent, meshes, &paving, pos, size, Quat::IDENTITY);
                }
            }
        }
        for step in -6..=6 {
            if step == 0 {
                continue;
            }
            let along = step as f32 * 4.5;
            for (pos, size) in [
                (
                    Vec3::new(along, 0.006, side * 32.),
                    Vec3::new(2., 0.01, 0.12),
                ),
                (
                    Vec3::new(side * 32., 0.006, along),
                    Vec3::new(0.12, 0.01, 2.),
                ),
            ] {
                if all || kind == "market.ground.markings" {
                    block(parent, meshes, &paint, pos, size, Quat::IDENTITY);
                }
            }
        }
        for stripe in -3..=3 {
            let across = side * 32. + stripe as f32 * 0.9;
            for (pos, size) in [
                (Vec3::new(0., 0.006, across), Vec3::new(2.4, 0.01, 0.45)),
                (Vec3::new(across, 0.006, 0.), Vec3::new(0.45, 0.01, 2.4)),
            ] {
                if all || kind == "market.ground.markings" {
                    block(parent, meshes, &paint, pos, size, Quat::IDENTITY);
                }
            }
        }
        for (pos, size) in [
            (
                Vec3::new(0., 0.16, side * bounds.z),
                Vec3::new(bounds.x * 2., 0.32, 0.22),
            ),
            (
                Vec3::new(side * bounds.x, 0.16, 0.),
                Vec3::new(0.22, 0.32, bounds.z * 2.),
            ),
        ] {
            if all || kind == "market.ground.boundaries" {
                block(parent, meshes, &stone, pos, size, Quat::IDENTITY);
            }
        }
    }
    if all || kind == "market.ground.paving" {
        for (position, size) in [
            (Vec3::new(-5.3, -0.045, 0.), Vec3::new(5.4, 0.02, 16.)),
            (Vec3::new(5.3, -0.045, 0.), Vec3::new(5.4, 0.02, 16.)),
            (Vec3::new(0., -0.045, 2.5), Vec3::new(5.2, 0.02, 11.)),
        ] {
            block(parent, meshes, &paving, position, size, Quat::IDENTITY);
        }
    }
    for x in -4_i32..4 {
        for z in -4..4 {
            let center = Vec3::new(x as f32 * 2. + 1., -0.03, z as f32 * 2. + 1.);
            if center.x.abs() < 3. && center.z > -9. && center.z < -3. {
                continue;
            }
            if all || kind == "market.ground.paving" {
                block(
                    parent,
                    meshes,
                    &tile[(x + z).rem_euclid(2) as usize],
                    center,
                    Vec3::new(1.95, 0.04, 1.95),
                    Quat::IDENTITY,
                );
            }
        }
    }
}
