use bevy::prelude::*;
use civic_game::STALL_HALF_SIZE;

type Part = (Mesh3d, MeshMaterial3d<StandardMaterial>);

pub(in crate::scene) struct Counter {
    base: Part,
    top: Part,
    produce: Part,
}

impl Counter {
    pub(in crate::scene) fn new(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let mut part = |size: Vec3, color: Color| {
            (
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(materials.add(color)),
            )
        };
        Self {
            base: part(Vec3::new(2.2, 0.90, 1.25), Color::srgb(0.39, 0.25, 0.16)),
            top: part(
                Vec3::new(STALL_HALF_SIZE.x * 2., 0.12, STALL_HALF_SIZE.z * 2.),
                Color::srgb(0.63, 0.44, 0.27),
            ),
            produce: part(Vec3::new(0.42, 0.18, 0.52), Color::srgb(0.72, 0.28, 0.16)),
        }
    }

    pub(in crate::scene) fn spawn(&self, parent: &mut ChildSpawnerCommands) {
        parent.spawn((self.base.clone(), Transform::from_xyz(0., 0.48, 0.)));
        parent.spawn((self.top.clone(), Transform::from_xyz(0., 0.96, 0.)));
        for x in [-0.65, 0., 0.65] {
            parent.spawn((self.produce.clone(), Transform::from_xyz(x, 1.10, 0.)));
        }
    }
}
