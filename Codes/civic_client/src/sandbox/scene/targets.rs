use super::SandboxEntity;
use crate::{assets::ClientAssets, character::spawn_character};
use bevy::prelude::*;
use civic_game::{Interactable, Interaction, Position};

pub(super) fn spawn_targets(
    commands: &mut Commands,
    assets: &ClientAssets,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    for (position, name, messages) in [
        (
            Vec2::new(3.0, 3.0),
            "Mara",
            &[
                "Welcome to the market! There's always something happening here.",
                "Residents gather here to trade and share news.",
                "Take your time exploring the neighborhood.",
            ][..],
        ),
        (
            Vec2::new(-4.0, 3.0),
            "Alex",
            &["Have a look around. The neighborhood is yours to explore."][..],
        ),
    ] {
        let entity = spawn_character(commands, &assets.character, position);
        commands.entity(entity).insert((
            SandboxEntity,
            Interactable {
                range: 2.5,
                interaction: Interaction::Dialogue {
                    speaker: Some(name.into()),
                    messages: messages.iter().map(|message| (*message).into()).collect(),
                },
            },
        ));
    }
    for (position, message) in [
        (
            Vec2::new(0.0, 5.0),
            "A community notice board. Local announcements will appear here.",
        ),
        (
            Vec2::new(5.0, 0.0),
            "A market display with information for visitors.",
        ),
    ] {
        commands.spawn((
            SandboxEntity,
            Position(position),
            Interactable {
                range: 2.5,
                interaction: Interaction::Dialogue {
                    speaker: None,
                    messages: vec![message.into()],
                },
            },
            Mesh3d(meshes.add(Cuboid::new(1.3, 1.5, 0.2))),
            MeshMaterial3d(materials.add(Color::srgb(0.45, 0.25, 0.1))),
            Transform::from_xyz(position.x, 0.75, position.y),
        ));
    }
}
