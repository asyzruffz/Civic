use super::edits::SceneEdits;
use crate::scene::venue::instantiated_root;
use bevy::prelude::*;
use civic_game::{SceneCatalog, SceneContent};
use civic_protocol::{GeneratedChoice, SceneSnapshot, SessionChannel};
use lightyear::prelude::{Connected, MessageSender, server::ClientOf};

pub(super) fn capture_root(world: &mut World) {
    if world.resource::<SceneEdits>().root_generated.is_some() {
        return;
    }
    let Some(root) = instantiated_root(world) else {
        return;
    };
    let generated = GeneratedChoice::capture(world, root);
    world.resource_mut::<SceneEdits>().root_generated = Some(generated);
}

type SceneClients<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static mut MessageSender<SceneSnapshot>),
    (With<ClientOf>, With<Connected>),
>;

pub(super) fn publish(
    mut edits: ResMut<SceneEdits>,
    content: Res<SceneContent>,
    catalog: Res<SceneCatalog>,
    mut clients: SceneClients,
) {
    let SceneContent::Ready(content) = *content else {
        return;
    };
    let Ok((client, mut sender)) = clients.single_mut() else {
        edits.sent = None;
        return;
    };
    if edits.sent != Some((client, edits.revision, content)) {
        sender.send::<SessionChannel>(edits.snapshot(catalog.default_location(), content));
        edits.sent = Some((client, edits.revision, content));
    }
}
