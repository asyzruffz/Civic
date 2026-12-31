#[test]
fn gameplay_features_share_state_when_installed_in_any_order() {
    use crate::{
        atlas::AtlasPlugin,
        career::{CareerPlugin, OpenBoard},
        interface::fixtures::standalone_fixture,
        inventory::InventoryPlugin,
        panels::PanelNavigation,
        quests::{QuestsPlugin, Tracking},
        session::{GameplayState, Session},
        work::WorkPlugin,
    };
    use bevy::prelude::*;
    use civic_game::{CareerAction, GameData, Kit, now_seconds};
    use civic_protocol::{SessionReply, SessionResult};

    let mut app = standalone_fixture();
    app.add_plugins(WorkPlugin);
    app.world_mut().resource_mut::<GameplayState>().error = Some("preserved".into());
    app.add_plugins((InventoryPlugin, CareerPlugin, QuestsPlugin, AtlasPlugin));
    assert_eq!(
        app.world().resource::<GameplayState>().error.as_deref(),
        Some("preserved")
    );
    app.world_mut().trigger(OpenBoard);
    assert!(app.world().resource::<PanelNavigation>().open());
    let role = app.world().resource::<GameData>().rules.starter;
    app.world_mut().resource_mut::<Tracking>().guide_to(role);
    let mut career = app.world().resource::<GameplayState>().career.clone();
    career
        .apply(
            app.world().resource::<GameData>(),
            CareerAction::Begin(role, Kit::Loan),
            now_seconds(),
            0,
        )
        .unwrap();
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(&mut world.resource_mut::<Session>(), CareerAction::View);
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Career(Box::new(career)),
        });
    app.update();
    assert!(app.world().resource::<GameplayState>().career.job.is_some());
    assert!(!app.world().resource::<PanelNavigation>().open());
    assert!(app.world().resource::<Tracking>().guide().is_none());
}

mod scenes_tests {
    use super::super::Session;
    use super::super::scenes::*;
    use crate::scene::{ClientScene, LoadingFootprints};
    use bevy::asset::AssetPlugin;
    use bevy::prelude::*;
    use civic_game::{AreaCollider, AssetRoot, CivicScenePlugin};
    use civic_game::{Placement, SceneContent, SceneRequest};
    use civic_protocol::SceneFootprint;
    use civic_protocol::{ScenePlacement, SceneSnapshot};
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
                .query::<&AreaCollider>()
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

use super::{state::Session, state_sync::apply_state};
use crate::character::LocallyControlled;
use bevy::prelude::*;
use civic_game::{Character, Facing, MoveIntent, Position};
use civic_protocol::{CharacterState, NetworkEntityId};

#[test]
fn snapshot_applies_server_facing_even_when_local_input_differs() {
    let mut app = App::new();
    let mut session = Session::default();
    session.latest = Some(CharacterState {
        entity: NetworkEntityId(1),
        position: [2.0, 0.0, 3.0],
        velocity: [0.0; 3],
        facing: [1.0, 0.0, 0.0],
        running: false,
    });
    app.insert_resource(session)
        .add_systems(Update, apply_state);
    let camera = app.world_mut().spawn_empty().id();
    let player = app
        .world_mut()
        .spawn((
            Character,
            MoveIntent(Vec3::NEG_Z),
            LocallyControlled { camera },
        ))
        .id();
    app.update();
    assert_eq!(app.world().get::<Facing>(player).unwrap().0, Vec3::X);
    assert_eq!(
        app.world().get::<MoveIntent>(player).unwrap().0,
        Vec3::NEG_Z
    );
    assert_eq!(
        app.world().get::<Position>(player).unwrap().0,
        Vec3::new(2.0, 0.0, 3.0)
    );
}
