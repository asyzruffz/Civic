use bevy::{asset::AssetPlugin, prelude::*};
use civic_game::*;

fn main() {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), CivicScenePlugin));
    app.finish();
    app.cleanup();
    let (area, obstacles, terrain) = market_geometry();
    let mut world = World::new();
    let mut ids = vec![
        world
            .spawn(SceneInfo {
                key: "market.root".into(),
                version: SCENE_VERSION,
                bounds: Some(area.half_size),
            })
            .id(),
    ];
    ids.push(
        world
            .spawn((
                LocalId("arrival".into()),
                Placement {
                    translation: PLAYER_SPAWN,
                    ..default()
                },
                PlayerSpawn,
            ))
            .id(),
    );
    for (index, obstacle) in obstacles.0.iter().enumerate() {
        ids.push(
            world
                .spawn((
                    LocalId(format!("solid-{index:03}")),
                    Placement {
                        translation: obstacle.center,
                        ..default()
                    },
                    SolidBox {
                        offset: Vec3::ZERO,
                        half_size: obstacle.bounds(),
                    },
                ))
                .id(),
        );
    }
    for (index, landing) in terrain.0.iter().enumerate() {
        ids.push(
            world
                .spawn((
                    LocalId(format!("terrain-{index:03}")),
                    Placement::default(),
                    SceneLanding {
                        half_width: landing.half_width,
                        back_z: landing.back_z,
                        platform_front_z: landing.platform_front_z,
                        ramp_end_z: landing.ramp_end_z,
                        height: landing.height,
                    },
                ))
                .id(),
        );
    }
    for (index, target) in targets().into_iter().enumerate() {
        let civic_game::Interaction::Dialogue { speaker, messages } =
            target.interactable.interaction;
        ids.push(
            world
                .spawn((
                    LocalId(format!("interaction-{index:03}")),
                    Placement {
                        translation: target.position,
                        ..default()
                    },
                    SceneDialogue {
                        range: target.interactable.range,
                        speaker,
                        messages,
                    },
                ))
                .id(),
        );
    }
    println!(
        "{}",
        app.world()
            .resource::<SceneSchema>()
            .serialize(&world, ids)
            .unwrap()
    );
}
