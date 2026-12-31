//! Server-owned access to one reachable locker or work surface.
use super::requests::reachable;
use bevy::prelude::*;
use civic_game::{AreaCollider, Career, Character, GameData, Interactable, Interaction, Position};
use civic_protocol::SessionResult;

#[derive(Component)]
pub(crate) struct OpenStorage(pub(super) String);

pub(crate) fn open_storage(
    In(key): In<String>,
    mut commands: Commands,
    data: Res<GameData>,
    players: Query<(Entity, &Position, &Career), With<Character>>,
    obstacles: Query<&AreaCollider>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok((player, pos, career)) = players.single() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    commands.entity(player).remove::<OpenStorage>();
    if !career.can_open_surface(&data, &key)
        || !targets.iter().any(|(at, target)| {
            matches!(&target.interaction, Interaction::Quest(k) if k == &key)
                && reachable(pos, at, target, &obstacles)
        })
    {
        return SessionResult::Rejected("Approach the locker or workstation first.".into());
    }
    commands.entity(player).insert(OpenStorage(key.clone()));
    SessionResult::Storage {
        key,
        career: Box::new(career.clone()),
    }
}
