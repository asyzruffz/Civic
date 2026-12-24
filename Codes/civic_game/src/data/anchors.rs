use super::GameData;
use crate::{ClientSceneEntity, Interactable, Interaction, InteractionPoint};
use bevy::prelude::*;

/// Owned by the authored scene entity so removal and replacement follow the scene lifecycle.
#[derive(Component)]
pub struct QuestAnchor(pub String);

pub(super) fn bind(
    mut commands: Commands,
    data: Res<GameData>,
    points: Query<(Entity, &InteractionPoint, Has<ClientSceneEntity>), Added<InteractionPoint>>,
) {
    for (entity, point, client) in &points {
        if point.dialogue == data.rules.board {
            if !client {
                commands.entity(entity).insert(Interactable {
                    range: point.range,
                    interaction: Interaction::CareerBoard,
                });
            }
            continue;
        }
        if data.name(&point.dialogue).is_none() {
            continue;
        }
        let mut target = commands.entity(entity);
        target.insert(QuestAnchor(point.dialogue.clone()));
        if !client {
            target.insert(Interactable {
                range: point.range,
                interaction: Interaction::Quest(point.dialogue.clone()),
            });
        }
    }
}
