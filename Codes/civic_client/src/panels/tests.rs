use super::{Page, PanelNavigation};
use crate::{
    flow::Screen,
    interface::fixtures::standalone_fixture,
    inventory::{InventoryPlugin, StorageAccess},
    session::{GameplayState, Session, StorageRequested},
};
use bevy::prelude::*;
use civic_game::CareerAction;
use civic_protocol::{SessionReply, SessionResult};

#[test]
fn replies_are_applied_without_the_interface_or_quest_plugins() {
    let mut app = standalone_fixture();
    app.add_plugins(InventoryPlugin);
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(&mut world.resource_mut::<Session>(), CareerAction::View);
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Rejected("unavailable".into()),
        });
    app.update();
    assert_eq!(
        app.world().resource::<GameplayState>().error.as_deref(),
        Some("unavailable")
    );
    assert!(app.world().resource::<GameplayState>().pending.is_none());

    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(&mut world.resource_mut::<Session>(), CareerAction::View);
        });
    let state = app.world().resource::<GameplayState>();
    let id = state.pending.unwrap();
    let career = state.career.clone();
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::ZERO);
    app.world_mut().trigger(StorageRequested {
        id,
        key: "locker.work.loan-cart".into(),
        position: Vec3::ZERO,
    });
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
    let panel_navigation = app.world().resource::<PanelNavigation>();
    assert_eq!(panel_navigation.page, Page::Bag);
    assert_eq!(
        app.world().resource::<StorageAccess>().key(),
        Some("locker.work.loan-cart")
    );
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    app.update();
    assert!(!app.world().resource::<PanelNavigation>().open());
    assert!(!app.world().resource::<StorageAccess>().is_open());
}
