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

struct LocalScene {
    placement: ScenePlacement,
    entity: Entity,
    proxy: Option<Entity>,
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
    snapshot: Option<SceneSnapshot>,
    active: BTreeMap<String, LocalScene>,
    pending: BTreeMap<String, LocalScene>,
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use civic_game::{AreaObstacle, AssetRoot, CivicScenePlugin};
    use civic_protocol::SceneFootprint;
    use std::{
        thread,
        time::{Duration, Instant},
    };

    #[test]
    fn snapshot_adds_replaces_and_removes_presentation_instances() {
        let mut app = App::new();
        app.insert_resource(AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fixtures"
        )));
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures").into(),
                ..default()
            },
            CivicScenePlugin,
        ))
        .init_resource::<Session>()
        .init_resource::<RemoteScenes>()
        .init_resource::<ClientScene>()
        .add_systems(Update, reconcile);
        app.finish();
        app.cleanup();
        let root = app
            .world_mut()
            .spawn(SceneRequest::for_client(
                "props.stall",
                Placement::default(),
            ))
            .id();
        app.world_mut().resource_mut::<ClientScene>().root = Some(root);
        let deadline = Instant::now() + Duration::from_secs(5);
        let content = loop {
            app.update();
            if let SceneContent::Ready(digest) = *app.world().resource::<SceneContent>() {
                break digest;
            }
            assert!(Instant::now() < deadline);
            thread::sleep(Duration::from_millis(1));
        };
        let placement = ScenePlacement {
            slot: "event".into(),
            key: "props.stall".into(),
            translation: [10., 0., 0.],
            rotation_degrees: [0.; 3],
            scale: [1.; 3],
            seed: None,
            footprints: vec![SceneFootprint {
                center: [10., 0.5, 0.],
                half_size: [1., 0.5, 1.],
            }],
            generated: vec![],
        };
        app.world_mut().resource_mut::<RemoteScenes>().snapshot = Some(SceneSnapshot {
            revision: 1,
            root_key: "locations.market".into(),
            content,
            generated: vec![],
            placements: vec![placement.clone()],
        });
        app.update();
        let proxy = app.world().resource::<RemoteScenes>().pending["event"]
            .proxy
            .unwrap();
        assert!(app.world().get::<LoadingFootprints>(proxy).is_some());
        let wait = |app: &mut App| {
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                app.update();
                if app.world().resource::<Session>().scene_ready {
                    break;
                }
                assert!(Instant::now() < deadline);
                thread::sleep(Duration::from_millis(1));
            }
        };
        wait(&mut app);
        assert!(app.world().get_entity(proxy).is_err());
        let first = app.world().resource::<RemoteScenes>().active["event"].entity;
        let mut moved = placement.clone();
        moved.translation[0] = 12.;
        app.world_mut().resource_mut::<RemoteScenes>().snapshot = Some(SceneSnapshot {
            revision: 2,
            root_key: "locations.market".into(),
            content,
            generated: vec![],
            placements: vec![moved],
        });
        app.world_mut().resource_mut::<Session>().scene_ready = false;
        wait(&mut app);
        assert!(app.world().get_entity(first).is_err());
        let second = app.world().resource::<RemoteScenes>().active["event"].entity;
        assert_ne!(first, second);
        assert_eq!(
            app.world_mut()
                .query::<&AreaObstacle>()
                .iter(app.world())
                .count(),
            0
        );
        app.world_mut().resource_mut::<RemoteScenes>().snapshot = Some(SceneSnapshot {
            revision: 3,
            root_key: "locations.market".into(),
            content,
            generated: vec![],
            placements: vec![],
        });
        app.update();
        assert!(app.world().get_entity(second).is_err());
        app.world_mut().resource_mut::<RemoteScenes>().snapshot = Some(SceneSnapshot {
            revision: 4,
            root_key: "locations.market".into(),
            content: [7; 32],
            generated: vec![],
            placements: vec![placement],
        });
        app.update();
        assert!(
            app.world()
                .resource::<Session>()
                .error
                .as_ref()
                .unwrap()
                .contains("does not match")
        );
    }
}
