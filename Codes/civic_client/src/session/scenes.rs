//! Reconcile server-owned scene snapshots with local presentation instances.
use super::Session;
use crate::flow::Screen;
use crate::scene::ClientScene;
use bevy::prelude::*;
use civic_game::{
    Placement, SceneContent, SceneError, SceneInstance, SceneRequest, default_scene_key,
};
use civic_protocol::{GeneratedChoice, ScenePlacement, SceneSnapshot};
use lightyear::prelude::{Connected, MessageReceiver};
use std::collections::BTreeMap;

struct LocalScene {
    placement: ScenePlacement,
    entity: Entity,
    proxy: Option<Entity>,
    visuals_started: bool,
}

/// Server collision bounds displayed while presentation assets are loading.
#[derive(Component)]
pub(crate) struct LoadingFootprints(pub Vec<civic_protocol::SceneFootprint>);

#[derive(Resource, Default)]
pub(super) struct RemoteScenes {
    snapshot: Option<SceneSnapshot>,
    active: BTreeMap<String, LocalScene>,
    pending: BTreeMap<String, LocalScene>,
}

pub(super) fn reset(mut commands: Commands, mut state: ResMut<RemoteScenes>) {
    for (_, scene) in std::mem::take(&mut state.active)
        .into_iter()
        .chain(std::mem::take(&mut state.pending))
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
        let Some(snapshot) = state.snapshot.clone() else {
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
                if snapshot.root_key != default_scene_key() || *local != snapshot.content =>
            {
                world.resource_mut::<Session>().error =
                    Some("Scene content does not match the server.".into());
                return;
            }
            SceneContent::Ready(_) => {}
        }
        if generated_choices(world, root) != snapshot.generated {
            world.resource_mut::<Session>().error =
                Some("Generated root scene does not match the server.".into());
            return;
        }
        let desired: BTreeMap<_, _> = snapshot
            .placements
            .into_iter()
            .map(|p| (p.slot.clone(), p))
            .collect();
        let stale: Vec<_> = state
            .pending
            .iter()
            .filter(|(slot, local)| desired.get(*slot) != Some(&local.placement))
            .map(|(slot, _)| slot.clone())
            .collect();
        for slot in stale {
            let local = state.pending.remove(&slot).unwrap();
            if let Ok(entity) = world.get_entity_mut(local.entity) {
                entity.despawn();
            }
            if let Some(proxy) = local.proxy
                && let Ok(entity) = world.get_entity_mut(proxy)
            {
                entity.despawn();
            }
        }
        let removed: Vec<_> = state
            .active
            .keys()
            .filter(|slot| !desired.contains_key(*slot))
            .cloned()
            .collect();
        for slot in removed {
            let local = state.active.remove(&slot).unwrap();
            if let Ok(entity) = world.get_entity_mut(local.entity) {
                entity.despawn();
            }
            if let Some(proxy) = local.proxy
                && let Ok(entity) = world.get_entity_mut(proxy)
            {
                entity.despawn();
            }
        }
        let mut starting = Vec::new();
        for (slot, local) in &mut state.pending {
            if world.get::<SceneInstance>(local.entity).is_some() && !local.visuals_started {
                local.visuals_started = true;
                starting.push(slot.clone());
            }
        }
        let done: Vec<_> = state
            .pending
            .iter()
            .filter_map(|(slot, local)| {
                if let Some(error) = world.get::<SceneError>(local.entity) {
                    Some((slot.clone(), Err(error.to_string())))
                } else if local.visuals_started && !starting.contains(slot) {
                    match visuals_ready(world, local.entity) {
                        Ok(true)
                            if generated_choices(world, local.entity)
                                == local.placement.generated =>
                        {
                            Some((slot.clone(), Ok(())))
                        }
                        Ok(true) => Some((
                            slot.clone(),
                            Err("generated scene does not match the server".into()),
                        )),
                        Ok(false) => None,
                        Err(error) => Some((slot.clone(), Err(error))),
                    }
                } else {
                    None
                }
            })
            .collect();
        for (slot, result) in done {
            let local = state.pending.remove(&slot).unwrap();
            match result {
                Ok(()) => {
                    if let Some(proxy) = local.proxy
                        && let Ok(entity) = world.get_entity_mut(proxy)
                    {
                        entity.despawn();
                    }
                    if let Some(mut visibility) = world.get_mut::<Visibility>(local.entity) {
                        *visibility = Visibility::Inherited;
                    }
                    if let Some(old) = state.active.insert(slot, local)
                        && let Ok(entity) = world.get_entity_mut(old.entity)
                    {
                        entity.despawn();
                    }
                }
                Err(error) => {
                    if let Ok(entity) = world.get_entity_mut(local.entity) {
                        entity.despawn();
                    }
                    if let Some(proxy) = local.proxy
                        && let Ok(entity) = world.get_entity_mut(proxy)
                    {
                        entity.despawn();
                    }
                    world.resource_mut::<Session>().error =
                        Some(format!("Scene synchronization failed: {error}"));
                    return;
                }
            }
        }
        if world.resource::<Session>().error.is_some() {
            return;
        }
        for (slot, placement) in desired {
            if state
                .active
                .get(&slot)
                .is_some_and(|local| local.placement == placement)
                || state.pending.contains_key(&slot)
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
                            LoadingFootprints(placement.footprints.clone()),
                            Transform::default(),
                            Visibility::default(),
                        ))
                        .id(),
                )
            };
            state.pending.insert(
                slot,
                LocalScene {
                    placement,
                    entity,
                    proxy,
                    visuals_started: false,
                },
            );
        }
        world.resource_mut::<Session>().scene_ready = state.pending.is_empty();
    });
}

fn generated_choices(world: &World, root: Entity) -> Vec<GeneratedChoice> {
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

pub(crate) fn visuals_ready(world: &World, root: Entity) -> Result<bool, String> {
    use bevy::asset::{LoadState, RecursiveDependencyLoadState};
    use bevy::world_serialization::{WorldAssetRoot, WorldInstance};
    let mut entities = vec![root];
    let mut index = 0;
    while index < entities.len() {
        let entity = entities[index];
        if world.contains_resource::<crate::scene::SceneVisualsEnabled>()
            && world.get::<civic_game::VisualKey>(entity).is_some()
            && world
                .get::<Children>(entity)
                .is_none_or(|children| children.is_empty())
        {
            return Ok(false);
        }
        if let Some(asset) = world.get::<WorldAssetRoot>(entity) {
            let server = world.resource::<AssetServer>();
            if let LoadState::Failed(error) = server.load_state(asset.id()) {
                return Err(error.to_string());
            }
            if let RecursiveDependencyLoadState::Failed(error) =
                server.recursive_dependency_load_state(asset.id())
            {
                return Err(error.to_string());
            }
            if !server.is_loaded_with_dependencies(asset.id())
                || world.get::<WorldInstance>(entity).is_none()
            {
                return Ok(false);
            }
        }
        if let Some(children) = world.get::<Children>(entity) {
            entities.extend(children.iter());
        }
        index += 1;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::AssetPlugin;
    use civic_game::{AreaObstacle, CivicScenePlugin};
    use std::time::{Duration, Instant};

    #[test]
    fn visual_readiness_waits_for_authored_visuals_to_be_built() {
        let mut app = App::new();
        app.insert_resource(crate::scene::SceneVisualsEnabled);
        let root = app.world_mut().spawn_empty().id();
        let visual = app
            .world_mut()
            .spawn((ChildOf(root), civic_game::VisualKey("test.visual".into())))
            .id();
        assert!(!visuals_ready(app.world(), root).unwrap());
        app.world_mut().spawn(ChildOf(visual));
        assert!(visuals_ready(app.world(), root).unwrap());
    }

    #[test]
    fn snapshot_adds_replaces_and_removes_presentation_instances() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin {
                file_path: concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets").into(),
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
            std::thread::sleep(Duration::from_millis(1));
        };
        let placement = ScenePlacement {
            slot: "event".into(),
            key: "props.stall".into(),
            translation: [10., 0., 0.],
            rotation_degrees: [0.; 3],
            scale: [1.; 3],
            seed: None,
            footprints: vec![civic_protocol::SceneFootprint {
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
                std::thread::sleep(Duration::from_millis(1));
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
