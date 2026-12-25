//! A skin changes the base color texture on one instance of the shared rig.
use bevy::{gltf::GltfMaterialName, prelude::*};

#[derive(Component, PartialEq)]
pub(crate) struct CharacterSkin(pub Option<Handle<Image>>);

#[derive(Component)]
pub(crate) struct OriginalSkin(Handle<StandardMaterial>);

type SkinChange = Or<(Changed<CharacterSkin>, Changed<Children>)>;

// A glTF instance can arrive after its selection, or be rebuilt by the editor.
pub(crate) fn apply_skins(
    mut commands: Commands,
    skins: Query<(Entity, &CharacterSkin), SkinChange>,
    children: Query<&Children>,
    mut meshes: Query<(
        &GltfMaterialName,
        &mut MeshMaterial3d<StandardMaterial>,
        Option<&OriginalSkin>,
    )>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (root, skin) in &skins {
        for descendant in children.iter_descendants(root) {
            let Ok((name, mut material, saved)) = meshes.get_mut(descendant) else {
                continue;
            };
            if name.0 != "skin" {
                continue;
            }
            let original = saved.map_or(&material.0, |saved| &saved.0).clone();
            if let Some(texture) = &skin.0 {
                let Some(mut instance) = materials.get(&original).cloned() else {
                    continue;
                };
                if saved.is_none() {
                    commands.entity(descendant).insert(OriginalSkin(original));
                }
                instance.base_color_texture = Some(texture.clone());
                material.0 = materials.add(instance);
            } else {
                material.0 = original;
            }
        }
    }
}
