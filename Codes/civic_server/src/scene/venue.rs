use crate::{career::check_locations, scene::doors};
use bevy::prelude::*;
use civic_game::{
    Character, CharacterCollision, Placement, Position, SceneCatalog, SceneContent, SceneError,
    SceneInstance, ScenePose, SceneRequest, select_scene_spawn,
};

#[derive(Resource, Default)]
pub enum SessionSceneStatus {
    #[default]
    Loading,
    Ready,
    Failed(String),
}

#[derive(Component)]
pub(super) struct SessionRoot;

pub(crate) fn setup_venue(mut commands: Commands, catalog: Res<SceneCatalog>) {
    commands.spawn((
        SessionRoot,
        SceneRequest::new(catalog.default_location(), Placement::default()),
    ));
}

pub(super) fn instantiated_root(world: &mut World) -> Option<Entity> {
    let root = world
        .query_filtered::<Entity, With<SessionRoot>>()
        .single(world)
        .ok()?;
    world.get::<SceneInstance>(root).map(|_| root)
}

fn fail(world: &mut World, message: String) {
    eprintln!("Session scene failed: {message}");
    *world.resource_mut::<SessionSceneStatus>() = SessionSceneStatus::Failed(message);
    world.write_message(AppExit::error());
}

pub(crate) fn activate_venue(world: &mut World) {
    if !matches!(
        world.resource::<SessionSceneStatus>(),
        SessionSceneStatus::Loading
    ) {
        return;
    }
    match world.resource::<SceneContent>() {
        SceneContent::Loading => return,
        SceneContent::Failed(error) => {
            fail(world, error.clone());
            return;
        }
        SceneContent::Ready(_) => {}
    }
    let mut roots = world.query_filtered::<Entity, With<SessionRoot>>();
    let Ok(root) = roots.single(world) else {
        return;
    };
    if let Some(error) = world.get::<SceneError>(root) {
        fail(world, error.to_string());
        return;
    }
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    if let Err(message) = check_locations(world).and_then(|_| doors::validate(world)) {
        fail(world, message);
        return;
    }
    let radius = world.resource::<CharacterCollision>().clearance_radius;
    let spawn = match select_scene_spawn(world, root, radius) {
        Ok(entity) => entity,
        Err(error) => {
            fail(world, error.to_string());
            return;
        }
    };
    let position = world.get::<ScenePose>(spawn).unwrap().0.translation();
    world.spawn((Character, Position(position)));
    *world.resource_mut::<SessionSceneStatus>() = SessionSceneStatus::Ready;
}
