//! Presentation for authored visual keys, independent of screens and networking.
use bevy::prelude::*;
use civic_game::{STALL_HALF_SIZE, VisualKey};

pub struct SceneVisualsPlugin;

impl Plugin for SceneVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            build_visuals.before(TransformSystems::Propagate),
        );
    }
}

type Part = (Mesh3d, MeshMaterial3d<StandardMaterial>);

pub(super) struct Counter {
    base: Part,
    top: Part,
    produce: Part,
}

impl Counter {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> Self {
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

    pub(super) fn spawn(&self, parent: &mut ChildSpawnerCommands) {
        parent.spawn((self.base.clone(), Transform::from_xyz(0., 0.48, 0.)));
        parent.spawn((self.top.clone(), Transform::from_xyz(0., 0.96, 0.)));
        for x in [-0.65, 0., 0.65] {
            parent.spawn((self.produce.clone(), Transform::from_xyz(x, 1.10, 0.)));
        }
    }
}

type NewVisual = (Added<VisualKey>, With<Transform>);

fn build_visuals(
    mut commands: Commands,
    visuals: Query<(Entity, &VisualKey), NewVisual>,
    mut counter: Local<Option<Counter>>,
    server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, key) in &visuals {
        commands.entity(entity).with_children(|parent| {
            let (file, scale, y) = match key.0.as_str() {
                "market.counter" => {
                    return counter
                        .get_or_insert_with(|| Counter::new(&mut meshes, &mut materials))
                        .spawn(parent);
                }
                "market.parasol" => ("market-parasol", 5.3, 0.05),
                "market.bench" => ("park-bench", 3., 0.05),
                "market.tree" => ("shade-tree", 2.1, 0.),
                "market.lamp" => ("street-lamp", 4., 0.),
                "market.sign" => ("market-sign", 3., 0.05),
                _ => {
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::from_length(0.65))),
                        MeshMaterial3d(materials.add(Color::srgb(0.95, 0.35, 0.52))),
                        Transform::from_xyz(0., 0.325, 0.),
                    ));
                    return;
                }
            };
            let asset = GltfAssetLabel::Scene(0).from_asset(format!("3D/market/{file}.glb"));
            parent.spawn((
                WorldAssetRoot(server.load(asset)),
                Transform::from_xyz(0., y, 0.).with_scale(Vec3::splat(scale)),
            ));
        });
    }
}
