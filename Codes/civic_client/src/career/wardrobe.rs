use super::desk::Desk;
use crate::{
    assets::ClientAssets,
    character::{CharacterSkin, LocallyControlled},
};
use bevy::prelude::*;

pub(super) fn dress_player(
    mut commands: Commands,
    desk: Res<Desk>,
    assets: Res<ClientAssets>,
    players: Query<&Children, With<LocallyControlled>>,
    models: Query<Option<&CharacterSkin>, With<WorldAssetRoot>>,
) {
    let role = desk
        .career
        .job
        .as_ref()
        .map_or(desk.career.active, |j| j.role);
    let texture = assets.character.outfits.get(&role);
    for player in &players {
        for child in player.iter() {
            if let Ok(current) = models.get(child)
                && current.and_then(|skin| skin.0.as_ref()) != texture
            {
                commands
                    .entity(child)
                    .insert(CharacterSkin(texture.cloned()));
            }
        }
    }
}
