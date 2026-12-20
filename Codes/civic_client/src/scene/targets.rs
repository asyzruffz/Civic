use super::SandboxEntity;
use crate::{assets::ClientAssets, character::spawn_character};
use bevy::prelude::*;
use civic_game::{Position, targets};

pub(super) fn spawn_targets(
    commands: &mut Commands,
    assets: &ClientAssets,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    for target in targets() {
        let position = target.position;
        if target.resident {
            let entity = spawn_character(commands, &assets.character, position);
            commands
                .entity(entity)
                .insert((SandboxEntity, target.interactable));
        } else {
            commands.spawn((
                SandboxEntity,
                Position(position),
                target.interactable,
                Mesh3d(meshes.add(Cuboid::new(1.3, 1.5, 0.2))),
                MeshMaterial3d(materials.add(Color::srgb(0.45, 0.25, 0.1))),
                Transform::from_translation(position + Vec3::Y * 0.75),
            ));
        }
    }
}
