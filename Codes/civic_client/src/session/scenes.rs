//! Reconcile server-owned scene snapshots with local presentation instances.
use super::Session;
use crate::{
    flow::Screen,
    scene::{ClientScene, LoadingFootprints, visuals_ready},
};
use bevy::prelude::*;
use civic_game::{Placement, SceneCatalog, SceneContent, SceneError, SceneInstance, SceneRequest};
use civic_protocol::{GeneratedChoice, ScenePlacement, SceneSnapshot};
use lightyear::prelude::{Connected, MessageReceiver};
use std::{collections::BTreeMap, mem};

pub(super) struct LocalScene {
    placement: ScenePlacement,
    pub(super) entity: Entity,
    pub(super) proxy: Option<Entity>,
}

impl LocalScene {
    fn clear_proxy(&mut self, world: &mut World) {
        if let Some(proxy) = self.proxy.take()
            && let Ok(entity) = world.get_entity_mut(proxy)
        {
            entity.despawn();
        }
    }

    fn despawn(&mut self, world: &mut World) {
        self.clear_proxy(world);
        if let Ok(entity) = world.get_entity_mut(self.entity) {
            entity.despawn();
        }
    }

    fn ready(&self, world: &World) -> Result<bool, String> {
        if let Some(error) = world.get::<SceneError>(self.entity) {
            return Err(error.to_string());
        }
        if world.get::<SceneInstance>(self.entity).is_none() || !visuals_ready(world, self.entity)?
        {
            return Ok(false);
        }
        if GeneratedChoice::capture(world, self.entity) != self.placement.generated {
            return Err("generated scene does not match the server".into());
        }
        Ok(true)
    }
}

#[derive(Resource, Default)]
pub(super) struct RemoteScenes {
    pub(super) snapshot: Option<SceneSnapshot>,
    pub(super) active: BTreeMap<String, LocalScene>,
    pub(super) pending: BTreeMap<String, LocalScene>,
}

pub(super) fn reset(mut commands: Commands, mut state: ResMut<RemoteScenes>) {
    for (_, scene) in mem::take(&mut state.active)
        .into_iter()
        .chain(mem::take(&mut state.pending))
    {
        commands.entity(scene.entity).try_despawn();
        if let Some(proxy) = scene.proxy {
            commands.entity(proxy).try_despawn();
        }
    }
    state.snapshot = None;
}

pub(super) fn receive(
    session: Res<Session>,
    mut state: ResMut<RemoteScenes>,
    mut receivers: Query<&mut MessageReceiver<SceneSnapshot>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut receiver) = receivers.get_mut(link) else {
        return;
    };
    for snapshot in receiver.receive() {
        if state.snapshot.as_ref().is_none_or(|old| {
            snapshot.revision > old.revision
                || (snapshot.revision == old.revision
                    && (snapshot.content != old.content || snapshot.root_key != old.root_key))
        }) {
            state.snapshot = Some(snapshot);
        }
    }
}

pub(super) fn recover(session: Res<Session>, mut next: ResMut<NextState<Screen>>) {
    if session.error.is_some() {
        next.set(Screen::Loading);
    }
}

pub(super) fn reconcile(world: &mut World) {
    let Some(root) = world.resource::<ClientScene>().root else {
        return;
    };
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    world.resource_scope(|world, mut state: Mut<RemoteScenes>| {
        let RemoteScenes {
            snapshot,
            active,
            pending,
        } = &mut *state;
        let Some(snapshot) = snapshot.as_ref() else {
            return;
        };
        match world.resource::<SceneContent>() {
            SceneContent::Loading => return,
            SceneContent::Failed(error) => {
                let message = error.clone();
                world.resource_mut::<Session>().error =
                    Some(format!("Scene content failed: {message}"));
                return;
            }
            SceneContent::Ready(local)
                if snapshot.root_key != world.resource::<SceneCatalog>().default_location()
                    || *local != snapshot.content =>
            {
                world.resource_mut::<Session>().error =
                    Some("Scene content does not match the server.".into());
                return;
            }
            SceneContent::Ready(_) => {}
        }
        if GeneratedChoice::capture(world, root) != snapshot.generated {
            world.resource_mut::<Session>().error =
                Some("Generated root scene does not match the server.".into());
            return;
        }
        let desired: BTreeMap<_, _> = snapshot
            .placements
            .iter()
            .map(|p| (p.slot.as_str(), p))
            .collect();
        pending.retain(|slot, local| {
            if desired.get(slot.as_str()).copied() == Some(&local.placement) {
                return true;
            }
            local.despawn(world);
            false
        });
        active.retain(|slot, local| {
            if desired.contains_key(slot.as_str()) {
                return true;
            }
            local.despawn(world);
            false
        });
        let done: Vec<_> = pending
            .iter()
            .filter_map(|(slot, local)| match local.ready(world) {
                Ok(false) => None,
                result => Some((slot.clone(), result)),
            })
            .collect();
        for (slot, result) in done {
            let mut local = pending.remove(&slot).unwrap();
            if let Err(error) = result {
                local.despawn(world);
                world.resource_mut::<Session>().error =
                    Some(format!("Scene synchronization failed: {error}"));
                return;
            }
            local.clear_proxy(world);
            if let Some(mut visibility) = world.get_mut::<Visibility>(local.entity) {
                *visibility = Visibility::Inherited;
            }
            if let Some(mut old) = active.insert(slot, local) {
                old.despawn(world);
            }
        }
        if world.resource::<Session>().error.is_some() {
            return;
        }
        for (slot, placement) in desired {
            if active
                .get(slot)
                .is_some_and(|local| &local.placement == placement)
                || pending.contains_key(slot)
            {
                continue;
            }
            let pose = Placement {
                translation: Vec3::from_array(placement.translation),
                rotation_degrees: Vec3::from_array(placement.rotation_degrees),
                scale: Vec3::from_array(placement.scale),
            };
            let mut request = SceneRequest::for_client(&placement.key, pose);
            if let Some(seed) = placement.seed {
                request = request.with_seed(seed);
            }
            let entity = world
                .spawn((request, ChildOf(root), Visibility::Hidden))
                .id();
            let proxy = if placement.footprints.is_empty() {
                None
            } else {
                Some(
                    world
                        .spawn((
                            LoadingFootprints(
                                placement
                                    .footprints
                                    .iter()
                                    .map(|bounds| {
                                        (
                                            Vec3::from_array(bounds.center),
                                            Vec3::from_array(bounds.half_size),
                                        )
                                    })
                                    .collect(),
                            ),
                            Transform::default(),
                            Visibility::default(),
                        ))
                        .id(),
                )
            };
            pending.insert(
                slot.to_owned(),
                LocalScene {
                    placement: placement.clone(),
                    entity,
                    proxy,
                },
            );
        }
        world.resource_mut::<Session>().scene_ready = pending.is_empty();
    });
}
