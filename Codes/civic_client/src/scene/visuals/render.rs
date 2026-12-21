use super::catalog::{Primitive, definitions};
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
            .unwrap_or(Vec3::ZERO)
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
    hierarchy: SceneHierarchy,
    VisualAssets {
        server,
        assets,
        mut meshes,
        mut materials,
    }: VisualAssets,
) {
    for (entity, key, shape, landing) in &visuals {
        let definition = definitions().get(&key.0);
        let behavior = definition.map_or("unknown", |v| v.behavior.as_str());
        if definition
            .and_then(|v| v.model.as_ref())
            .is_some_and(|v| v.occluder)
            && let Some(shape) = shape
        {
            commands.entity(entity).insert(CameraOccluder {
                half_size: shape.half_size,
            });
        }
        commands.entity(entity).with_children(|parent| {
            if behavior == "landing" {
                if let Some(landing) = landing {
                    if let Some([r, g, b]) = definition.and_then(|visual| visual.color) {
                        super::super::prefabs::landing(
                            parent,
                            &mut meshes,
                            &mut materials,
                            *landing,
                            Color::srgb(r, g, b),
                        );
                    }
                }
                return;
            }
            if matches!(behavior, "cuboids" | "composite") {
                if let Some(definition) = definition {
                    let bounds = hierarchy.bounds(entity);
                    let solid = shape.map_or(Vec3::ZERO, |value| value.half_size);
                    if behavior == "composite" {
                        let offset = if definition.ground_offset {
                            -solid.y
                        } else {
                            0.
                        };
                        parent
                            .spawn((Transform::from_xyz(0., offset, 0.), Visibility::default()))
                            .with_children(|parts| {
                                spawn_primitives(
                                    parts,
                                    &definition.primitives,
                                    bounds,
                                    solid,
                                    &mut meshes,
                                    &mut materials,
                                );
                                if let Some(model) = &definition.model {
                                    let asset =
                                        GltfAssetLabel::Scene(0).from_asset(model.path.clone());
                                    parts.spawn((
                                        WorldAssetRoot(server.load(asset)),
                                        Transform::from_translation(Vec3::from_array(model.offset))
                                            .with_scale(Vec3::splat(model.scale)),
                                    ));
                                }
                            });
                    } else {
                        spawn_primitives(
                            parent,
                            &definition.primitives,
                            bounds,
                            solid,
                            &mut meshes,
                            &mut materials,
                        );
                        for key in &definition.includes {
                            if let Some(part) = definitions().get(key) {
                                spawn_primitives(
                                    parent,
                                    &part.primitives,
                                    bounds,
                                    solid,
                                    &mut meshes,
                                    &mut materials,
                                );
                            }
                        }
                    }
                }
                return;
            }
            if behavior == "character" {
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
            if let Some(model) = definition.and_then(|v| v.model.as_ref()) {
                let mut offset = Vec3::from_array(model.offset);
                if model.ground {
                    offset.y -= shape.map_or(0., |v| v.half_size.y);
                }
                let asset = GltfAssetLabel::Scene(0).from_asset(model.path.clone());
                parent.spawn((
                    WorldAssetRoot(server.load(asset)),
                    Transform::from_translation(offset).with_scale(Vec3::splat(model.scale)),
                ));
            } else {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::from_length(0.65))),
                    MeshMaterial3d(materials.add(Color::srgb(0.95, 0.35, 0.52))),
                    Transform::from_xyz(0., 0.325, 0.),
                ));
            }
        });
    }
}

fn spawn_primitives(
    parent: &mut ChildSpawnerCommands,
    primitives: &[Primitive],
    bounds: Vec3,
    solid: Vec3,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    for primitive in primitives {
        let size = Vec3::from_array(primitive.size)
            + Vec3::from_array(primitive.size_from_bounds) * bounds
            + Vec3::from_array(primitive.size_from_solid) * solid;
        let position = Vec3::from_array(primitive.position)
            + Vec3::from_array(primitive.position_from_bounds) * bounds;
        let [r, g, b] = primitive.color;
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::from_size(size))),
            MeshMaterial3d(materials.add(Color::srgb(r, g, b))),
            Transform::from_translation(position),
        ));
    }
}
