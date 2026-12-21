use bevy::prelude::*;
use civic_game::{
    Character, Placement, PlayableArea, Position, SceneError, SceneInfo, SceneInstance,
    SceneInstanceMode, ScenePose, SceneRequest, select_scene_spawn,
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

pub(crate) fn setup_market(mut commands: Commands) {
    commands.spawn((
        SessionRoot,
        SceneRequest::with_mode(
            "market.root",
            Placement::default(),
            SceneInstanceMode::Server,
        ),
    ));
}

pub(crate) fn activate_market(world: &mut World) {
    if !matches!(
        world.resource::<SessionSceneStatus>(),
        SessionSceneStatus::Loading
    ) {
        return;
    }
    match world.resource::<civic_game::SceneContent>() {
        civic_game::SceneContent::Loading => return,
        civic_game::SceneContent::Failed(error) => {
            let message = error.clone();
            *world.resource_mut::<SessionSceneStatus>() = SessionSceneStatus::Failed(message);
            world.write_message(AppExit::error());
            return;
        }
        civic_game::SceneContent::Ready(_) => {}
    }
    let mut roots = world.query_filtered::<Entity, With<SessionRoot>>();
    let Ok(root) = roots.single(world) else {
        return;
    };
    if let Some(error) = world.get::<SceneError>(root) {
        let message = error.to_string();
        *world.resource_mut::<SessionSceneStatus>() = SessionSceneStatus::Failed(message.clone());
        eprintln!("Session scene failed: {message}");
        world.write_message(AppExit::error());
        return;
    }
    if world.get::<SceneInstance>(root).is_none() {
        return;
    }
    let radius = world.resource::<PlayableArea>().clearance_radius;
    let spawn = match select_scene_spawn(world, root, radius) {
        Ok(entity) => entity,
        Err(error) => {
            let message = error.to_string();
            *world.resource_mut::<SessionSceneStatus>() =
                SessionSceneStatus::Failed(message.clone());
            eprintln!("Session scene failed: {message}");
            world.write_message(AppExit::error());
            return;
        }
    };
    let position = world.get::<ScenePose>(spawn).unwrap().0.translation();
    let bounds = world
        .get::<Children>(root)
        .into_iter()
        .flatten()
        .find_map(|child| world.get::<SceneInfo>(*child).and_then(|info| info.bounds));
    if let Some(half_size) = bounds {
        world.resource_mut::<PlayableArea>().half_size = half_size;
    }
    world.spawn((Character, Position(position)));
    *world.resource_mut::<SessionSceneStatus>() = SessionSceneStatus::Ready;
}
