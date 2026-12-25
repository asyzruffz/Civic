use super::{
    catalog::{ModelDefinition, Primitive, VisualCatalog, VisualDefinition},
    readiness::VisualBuild,
};
use crate::{
    animation::{AnimationRequest, AnimationRig},
    assets::ClientAssets,
    camera::CameraOccluder,
    character::CharacterSkin,
    scene::prefabs::landing as spawn_landing,
};
use bevy::{ecs::system::SystemParam, prelude::*};
use civic_game::{AssetRoot, OcclusionBounds, SceneLanding, SolidBox, VisualKey};
use std::collections::HashMap;

type NewVisual = (Without<VisualBuild>, With<Transform>);
type VisualData<'a> = (
    Entity,
    &'a VisualKey,
    Option<&'a SolidBox>,
    Option<&'a SceneLanding>,
    Option<&'a OcclusionBounds>,
);

#[derive(SystemParam)]
pub(super) struct VisualAssets<'w> {
    server: Res<'w, AssetServer>,
    root: Res<'w, AssetRoot>,
    assets: Option<Res<'w, ClientAssets>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
}

pub(super) fn build_visuals(
    mut commands: Commands,
    visuals: Query<VisualData, NewVisual>,
    catalog: Res<VisualCatalog>,
    mut assets: VisualAssets,
) {
    let mut batch = CuboidBatch::default();
    for (entity, key, shape, landing, bounds) in &visuals {
        let mut owner = commands.entity(entity);
        let definition = match catalog.resolve(key, shape, landing) {
            Ok(definition) => definition,
            Err(message) => {
                owner
                    .insert(VisualBuild::Failed(message))
                    .with_children(|parent| {
                        // Keep invalid visual references visible and selectable in the editor.
                        parent.spawn((
                            Mesh3d(assets.meshes.add(Cuboid::from_length(0.65))),
                            MeshMaterial3d(assets.materials.add(Color::srgb(0.95, 0.35, 0.52))),
                            Transform::from_xyz(0., 0.325, 0.),
                        ));
                    });
                continue;
            }
        };
        if let VisualDefinition::Model { model } | VisualDefinition::Composite { model, .. } =
            definition
            && model.occluder
            && let Some(half_size) = bounds
                .map(|b| b.half_size)
                .or_else(|| shape.map(|s| s.half_size))
        {
            owner.insert(CameraOccluder { half_size });
        }
        let solid = shape.map_or(Vec3::ZERO, |shape| shape.half_size);
        owner
            .insert(VisualBuild::Built)
            .with_children(|parent| match definition {
                VisualDefinition::Landing { color: [r, g, b] } => {
                    if let Some(landing) = landing {
                        spawn_landing(
                            parent,
                            &mut assets.meshes,
                            &mut assets.materials,
                            *landing,
                            Color::srgb(*r, *g, *b),
                        );
                    }
                }
                VisualDefinition::Cuboids { primitives, .. } => {
                    batch.spawn(parent, primitives, solid, &mut assets);
                }
                VisualDefinition::Composite {
                    model,
                    primitives,
                    ground_offset,
                    ..
                } => {
                    let y = if *ground_offset { -solid.y } else { 0. };
                    parent
                        .spawn((Transform::from_xyz(0., y, 0.), Visibility::default()))
                        .with_children(|parts| {
                            batch.spawn(parts, primitives, solid, &mut assets);
                            assets.spawn_model(parts, model, solid.y);
                        });
                }
                VisualDefinition::Character { preview, skin } => {
                    assets.spawn_character(parent, preview.as_ref(), skin.as_deref())
                }
                VisualDefinition::Model { model } => {
                    assets.spawn_model(parent, model, solid.y);
                }
            });
    }
}

impl VisualAssets<'_> {
    fn spawn_model(
        &self,
        parent: &mut ChildSpawnerCommands,
        model: &ModelDefinition,
        half_height: f32,
    ) -> Entity {
        let mut offset = Vec3::from_array(model.offset);
        if model.ground {
            offset.y -= half_height;
        }
        let asset =
            GltfAssetLabel::Scene(model.scene).from_asset(self.root.asset_path(&model.path));
        parent
            .spawn((
                WorldAssetRoot(self.server.load(asset)),
                Transform::from_translation(offset).with_scale(Vec3::splat(model.scale)),
            ))
            .id()
    }

    fn spawn_character(
        &mut self,
        parent: &mut ChildSpawnerCommands,
        preview: Option<&ModelDefinition>,
        skin: Option<&str>,
    ) {
        let model_entity = if let Some(assets) = &self.assets {
            let character = &assets.character;
            parent
                .spawn((
                    WorldAssetRoot(character.scene.clone()),
                    Transform::from_scale(Vec3::splat(character.scale)),
                    AnimationRig {
                        graph: character.graph.clone(),
                        root_name: character.skeleton_root.clone(),
                    },
                    AnimationRequest::looping(character.idle),
                ))
                .id()
        } else if let Some(model) = preview {
            self.spawn_model(parent, model, 0.)
        } else {
            parent.spawn((
                Mesh3d(self.meshes.add(Capsule3d::new(0.28, 1.15))),
                MeshMaterial3d(self.materials.add(Color::srgb(0.38, 0.57, 0.75))),
                Transform::from_xyz(0., 0.86, 0.),
            ));
            return;
        };
        if let Some(path) = skin {
            parent
                .commands()
                .entity(model_entity)
                .insert(CharacterSkin(Some(
                    self.server.load(self.root.asset_path(path)),
                )));
        }
    }
}

/// Share identical geometry and colors during a scene build. Only spawned entities retain handles.
#[derive(Default)]
struct CuboidBatch {
    meshes: HashMap<[u32; 3], Handle<Mesh>>,
    materials: HashMap<[u32; 3], Handle<StandardMaterial>>,
}

impl CuboidBatch {
    fn spawn(
        &mut self,
        parent: &mut ChildSpawnerCommands,
        primitives: &[Primitive],
        solid: Vec3,
        assets: &mut VisualAssets,
    ) {
        for primitive in primitives {
            let size = Vec3::from_array(primitive.size)
                + Vec3::from_array(primitive.size_from_solid) * solid;
            let position = Vec3::from_array(primitive.position);
            let mesh = self
                .meshes
                .entry(size.to_array().map(f32::to_bits))
                .or_insert_with(|| assets.meshes.add(Cuboid::from_size(size)));
            let material = self
                .materials
                .entry(primitive.color.map(f32::to_bits))
                .or_insert_with(|| {
                    let [r, g, b] = primitive.color;
                    assets.materials.add(Color::srgb(r, g, b))
                });
            parent.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(position),
            ));
        }
    }
}
