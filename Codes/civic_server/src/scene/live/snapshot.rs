use super::edits::SceneEdits;
use crate::scene::venue::SessionRoot;
use bevy::prelude::*;
use civic_game::{SceneCatalog, SceneContent, SceneInstance};
use civic_protocol::{GeneratedChoice, SceneSnapshot, SessionChannel};
use lightyear::prelude::{Connected, MessageSender, server::ClientOf};

pub(super) fn generated_choices(world: &World, root: Entity) -> Vec<GeneratedChoice> {
    SceneInstance::generated(world, root)
        .into_iter()
        .map(|(path, key, pose)| GeneratedChoice {
            path,
            key,
            translation: pose.translation.to_array(),
            rotation_degrees: pose.rotation_degrees.to_array(),
            scale: pose.scale.to_array(),
        })
        .collect()
}

pub(super) fn capture_root(world: &mut World) {
    if world.resource::<SceneEdits>().root_generated.is_some() {
        return;
    }
    let mut roots = world.query_filtered::<Entity, With<SessionRoot>>();
    let Ok(root) = roots.single(world) else {
        return;
    };
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    let generated = generated_choices(world, root);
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
