use super::{WorkFocus, WorkPlugin, props};
use crate::{
    interface::fixtures::standalone_fixture,
    inventory::Selection,
    panels::PanelNavigation,
    quests::Tracking,
    session::{GameplayState, Session},
};
use bevy::prelude::*;
use civic_game::{AssetRoot, CareerAction, GameData};
use civic_protocol::{SessionReply, SessionResult};

#[test]
fn work_operates_without_other_gameplay_features() {
    let mut app = standalone_fixture();
    app.add_plugins(WorkPlugin);
    app.update();
    assert!(app.world().contains_resource::<WorkFocus>());
    assert!(!app.world().contains_resource::<Tracking>());
    assert!(!app.world().contains_resource::<Selection>());
    assert!(!app.world().contains_resource::<PanelNavigation>());
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(&mut world.resource_mut::<Session>(), CareerAction::View);
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Rejected("not available".into()),
        });
    app.update();
    assert_eq!(
        app.world().resource::<GameplayState>().error.as_deref(),
        Some("not available")
    );
    assert!(!app.world().contains_resource::<PanelNavigation>());
}

#[test]
fn interacting_with_a_locker_opens_only_the_confirmed_location() {
    use crate::{
        inventory::{InventoryPlugin, StorageAccess},
        panels::{Page, PanelNavigation},
        session::Session,
    };
    use bevy::window::PrimaryWindow;
    use civic_game::{InteractionPoint, Position};
    use civic_protocol::{SessionReply, SessionResult};

    let mut app = standalone_fixture();
    app.add_plugins((WorkPlugin, InventoryPlugin));
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app.world_mut().spawn((
        Position(Vec3::ZERO),
        InteractionPoint {
            range: 2.35,
            dialogue: "locker.work.loan-cart".into(),
        },
    ));
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::ZERO);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyE);
    app.update();
    let state = app.world().resource::<GameplayState>();
    let id = state.pending.expect("interaction sends a storage request");
    let career = state.career.clone();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Storage {
                key: "locker.work.loan-cart".into(),
                career: Box::new(career.clone()),
            },
        });
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::X);
    app.update();
    assert!(!app.world().resource::<StorageAccess>().is_open());
    assert!(!app.world().resource::<PanelNavigation>().open());

    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::ZERO);
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(KeyCode::KeyE);
    app.update();
    let id = app
        .world()
        .resource::<GameplayState>()
        .pending
        .expect("a second interaction sends a request");
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Storage {
                key: "locker.work.loan-cart".into(),
                career: Box::new(career),
            },
        });
    app.update();
    assert_eq!(app.world().resource::<PanelNavigation>().page, Page::Bag);
    assert_eq!(
        app.world().resource::<StorageAccess>().key(),
        Some("locker.work.loan-cart")
    );
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::X);
    app.update();
    assert!(!app.world().resource::<StorageAccess>().is_open());
    assert!(!app.world().resource::<PanelNavigation>().open());
}

#[test]
fn stock_follows_confirmed_pickup_and_release() {
    use crate::character::LocallyControlled;
    use civic_game::{InteractionPoint, LocalId, Position, Stroke, VisualKey};

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let mut state = GameplayState::new(&data);
    state
        .career
        .apply(&data, CareerAction::Practice, 0, 0)
        .unwrap();
    state
        .career
        .apply(
            &data,
            CareerAction::Operate {
                step: 0,
                input: Stroke::Use,
            },
            0,
            0,
        )
        .unwrap();
    let mut app = App::new();
    app.insert_resource(state)
        .insert_resource(data)
        .add_systems(Update, props::display);
    let player = app
        .world_mut()
        .spawn(LocallyControlled {
            camera: Entity::PLACEHOLDER,
        })
        .id();
    let cart = app
        .world_mut()
        .spawn((
            InteractionPoint {
                range: 2.6,
                dialogue: "work.loan-cart".into(),
            },
            Position(Vec3::ZERO),
        ))
        .id();
    let stock = app
        .world_mut()
        .spawn((
            ChildOf(cart),
            LocalId("stock".into()),
            Visibility::Inherited,
        ))
        .id();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Visibility>(stock), Some(&Visibility::Hidden));
    let (parent, key) = world
        .query::<(&ChildOf, &VisualKey)>()
        .iter(world)
        .find(|(p, _)| p.parent() == player)
        .unwrap();
    assert_eq!(parent.parent(), player);
    assert_eq!(key.0, "models.work.items.satchel");
    world.resource_scope(|world, mut state: Mut<GameplayState>| {
        state
            .career
            .apply(world.resource::<GameData>(), CareerAction::Release, 0, 0)
            .unwrap();
    });
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Visibility>(stock), Some(&Visibility::Inherited));
    assert_eq!(world.query::<&VisualKey>().iter(world).count(), 0);
}
