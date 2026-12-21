use super::counter::Counter;
use crate::{
    animation::{AnimationRequest, AnimationRig},
    assets::ClientAssets,
    camera::CameraOccluder,
};
use bevy::prelude::*;
use civic_game::{SceneInfo, SceneLanding, SolidBox, VisualKey};

type NewVisual = (Added<VisualKey>, With<Transform>);
type VisualData<'a> = (
    Entity,
    &'a VisualKey,
    Option<&'a SolidBox>,
    Option<&'a SceneLanding>,
);

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct SceneHierarchy<'w, 's> {
    parents: Query<'w, 's, &'static ChildOf>,
    children: Query<'w, 's, &'static Children>,
    info: Query<'w, 's, &'static SceneInfo>,
}

impl SceneHierarchy<'_, '_> {
    fn bounds(&self, entity: Entity) -> Vec3 {
        self.parents
            .iter_ancestors(entity)
            .find_map(|ancestor| {
                self.children
                    .get(ancestor)
                    .ok()?
                    .iter()
                    .find_map(|child| self.info.get(child).ok()?.bounds)
            })
            .unwrap_or(Vec3::splat(38.))
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct VisualAssets<'w> {
    server: Res<'w, AssetServer>,
    assets: Option<Res<'w, ClientAssets>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

pub(super) fn build_visuals(
    mut commands: Commands,
    visuals: Query<VisualData, NewVisual>,
    mut counter: Local<Option<Counter>>,
    hierarchy: SceneHierarchy,
    VisualAssets {
        server,
        assets,
        mut meshes,
        mut materials,
    }: VisualAssets,
) {
    for (entity, key, shape, landing) in &visuals {
        let key = key.0.as_str();
        if key.starts_with("market.shop.")
            && let Some(shape) = shape
        {
            commands.entity(entity).insert(CameraOccluder {
                half_size: shape.half_size,
            });
        }
        commands.entity(entity).with_children(|parent| {
            if key == "market.walkway" {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1., 0.04, 1.))),
                    MeshMaterial3d(materials.add(Color::srgb(0.62, 0.61, 0.56))),
                    Transform::default(),
                ));
                return;
            }
            if key == "market.ground" || key.starts_with("market.ground.") {
                return super::super::prefabs::ground(
                    parent,
                    &mut meshes,
                    &mut materials,
                    key,
                    hierarchy.bounds(entity),
                );
            }
            if key == "market.landing" {
                if let Some(landing) = landing {
                    super::super::prefabs::landing(parent, &mut meshes, &mut materials, *landing);
                }
                return;
            }
            if key == "market.stall" {
                let y = shape.map_or(0., |s| -s.half_size.y);
                parent
                    .spawn((Transform::from_xyz(0., y, 0.), Visibility::default()))
                    .with_children(|parts| {
                        counter
                            .get_or_insert_with(|| Counter::new(&mut meshes, &mut materials))
                            .spawn(parts);
                        let asset =
                            GltfAssetLabel::Scene(0).from_asset("3D/market/market-parasol.glb");
                        parts.spawn((
                            WorldAssetRoot(server.load(asset)),
                            Transform::from_xyz(0., 0.05, 0.).with_scale(Vec3::splat(5.3)),
                        ));
                    });
                return;
            }
            if key == "market.counter" {
                return counter
                    .get_or_insert_with(|| Counter::new(&mut meshes, &mut materials))
                    .spawn(parent);
            }
            if key == "market.rail" {
                if let Some(shape) = shape {
                    let back = shape.half_size.x > shape.half_size.z;
                    let size = if back {
                        Vec3::new(shape.half_size.x * 2., 0.45, shape.half_size.z * 2.)
                    } else {
                        Vec3::new(shape.half_size.x * 2., 1.04, shape.half_size.z * 2.)
                    };
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::from_size(size))),
                        MeshMaterial3d(materials.add(Color::srgb(0.63, 0.44, 0.27))),
                        Transform::from_xyz(0., if back { 0.12 } else { -0.48 }, 0.),
                    ));
                }
                return;
            }
            if key == "market.resident" {
                if let Some(assets) = assets.as_ref() {
                    parent.spawn((
                        WorldAssetRoot(assets.character.scene.clone()),
                        Transform::from_scale(Vec3::splat(assets.character.scale)),
                        AnimationRig {
                            graph: assets.character.graph.clone(),
                            root_name: assets.character.skeleton_root.clone(),
                        },
                        AnimationRequest::looping(assets.character.idle),
                    ));
                } else {
                    parent.spawn((
                        Mesh3d(meshes.add(Capsule3d::new(0.28, 1.15))),
                        MeshMaterial3d(materials.add(Color::srgb(0.38, 0.57, 0.75))),
                        Transform::from_xyz(0., 0.86, 0.),
                    ));
                }
                return;
            }
            if key == "market.notice" {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.3, 1.5, 0.2))),
                    MeshMaterial3d(materials.add(Color::srgb(0.45, 0.25, 0.1))),
                    Transform::from_xyz(0., 0.75, 0.),
                ));
                return;
            }
            let yaw = if key.ends_with(".p90") {
                std::f32::consts::FRAC_PI_2
            } else if key.ends_with(".n90") {
                -std::f32::consts::FRAC_PI_2
            } else if key.ends_with(".p180") {
                std::f32::consts::PI
            } else {
                0.
            };
            let (file, scale, offset) = if key.starts_with("market.shop.") {
                let file = if key.contains(".corner.") {
                    "shop-corner"
                } else if key.contains(".front.") {
                    "shop-front"
                } else if key.contains(".low.") {
                    "shop-low"
                } else if key.contains(".townhouse.") {
                    "townhouse"
                } else {
                    "workshop"
                };
                (
                    file,
                    8.4,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y), 0.),
                )
            } else if key.starts_with("market.sedan.") {
                (
                    "parked-sedan",
                    1.45,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y) + 0.01, 0.),
                )
            } else if key.starts_with("market.van.") {
                (
                    "delivery-van",
                    1.45,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y) + 0.01, 0.),
                )
            } else if key == "market.tree" {
                (
                    "shade-tree",
                    2.1,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y), 0.),
                )
            } else if key.starts_with("market.lamp") {
                (
                    "street-lamp",
                    4.,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y), 0.),
                )
            } else if key == "market.bench" {
                (
                    "park-bench",
                    3.,
                    shape.map_or(Vec3::Y * 0.05, |v| {
                        Vec3::new(-0.6, -v.half_size.y + 0.05, 0.3)
                    }),
                )
            } else if key == "market.sign" || key.starts_with("market.sign.") {
                (
                    "market-sign",
                    3.,
                    Vec3::new(0., -shape.map_or(0., |v| v.half_size.y) + 0.05, 0.),
                )
            } else if key == "market.parasol" {
                ("market-parasol", 5.3, Vec3::Y * 0.05)
            } else {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::from_length(0.65))),
                    MeshMaterial3d(materials.add(Color::srgb(0.95, 0.35, 0.52))),
                    Transform::from_xyz(0., 0.325, 0.),
                ));
                return;
            };
            let asset = GltfAssetLabel::Scene(0).from_asset(format!("3D/market/{file}.glb"));
            parent.spawn((
                WorldAssetRoot(server.load(asset)),
                Transform::from_translation(offset)
                    .with_rotation(Quat::from_rotation_y(yaw))
                    .with_scale(Vec3::splat(scale)),
            ));
        });
    }
}
