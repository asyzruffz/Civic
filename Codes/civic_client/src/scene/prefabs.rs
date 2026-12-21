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
    color: Color,
) {
    let stone = materials.add(color);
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
