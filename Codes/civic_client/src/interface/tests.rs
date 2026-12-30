use super::{controls::cleanup, review::ReviewState};
use crate::{
    career::{self, OpenBoard},
    gameplay::GameplayPlugin,
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
    interaction::PendingInteraction,
    interface::fixtures::*,
    inventory::StorageAccess,
    panels::{self, Control, Page, PanelNavigation, PanelRoot},
    session::{self, GameplayState},
};
use bevy::{prelude::*, ui_widgets::Activate};
use civic_game::{AssetRoot, CareerAction, GameData, Kit};

#[test]
fn board_and_shortcut_block_gameplay_until_escape_and_reset_on_exit() {
    let mut app = fixture();
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<PanelNavigation>().page, Page::Board);
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Career)
    );
    app.world_mut()
        .resource_mut::<GameplayState>()
        .career
        .apply(data(), CareerAction::Begin(STUDENT, Kit::Loan), 0, 0)
        .unwrap();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(app.world().resource::<GameplayState>().career.job.is_some());
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.press(KeyCode::KeyC);
    app.update();
    assert_eq!(app.world().resource::<PanelNavigation>().page, Page::Paths);
    let root = app.world_mut().spawn(PanelRoot).id();
    app.add_systems(
        PostUpdate,
        (cleanup, panels::reset, session::reset_state).chain(),
    );
    app.update();
    assert!(app.world().resource::<GameplayState>().career.job.is_none());
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(app.world().get_entity(root).is_err());
}

#[test]
fn career_shortcut_respects_dialogue_and_pending_interactions() {
    let mut app = fixture();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::KeyC);
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, true);
    app.update();
    assert!(!app.world().resource::<PanelNavigation>().open());
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, false);
    app.world_mut().resource_mut::<PendingInteraction>().0 = Some(1);
    app.update();
    assert!(!app.world().resource::<PanelNavigation>().open());
}

#[test]
fn shortcuts_open_distinct_pages_and_keep_the_current_profession() {
    let mut app = fixture();
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(
        app.world()
            .resource::<career::Browse>()
            .selected
            .profile(data())
            .stage,
        0
    );
    app.world_mut().resource_mut::<career::Browse>().selected = MUSICIAN;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<career::Browse>().selected, STUDENT);
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::World);
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    let mut bindings = app.world_mut().resource_mut::<KeyBindings>();
    assert!(bindings.bind(Action::Forward, KeyCode::KeyK).is_err());
    bindings.bind(Action::Skills, KeyCode::KeyU).unwrap();
    bindings.bind(Action::Forward, KeyCode::KeyK).unwrap();
    bindings.bind(Action::Career, KeyCode::KeyI).unwrap();
    bindings.bind(Action::Journal, KeyCode::KeyL).unwrap();
    bindings.bind(Action::Back, KeyCode::KeyP).unwrap();
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::World);
    assert_eq!(press(&mut app, KeyCode::KeyU), Page::Skills);
    assert_eq!(press(&mut app, KeyCode::KeyI), Page::Paths);
    assert_eq!(press(&mut app, KeyCode::KeyL), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyP), Page::World);
}

#[test]
fn back_restores_the_previous_view_and_never_reopens_storage() {
    let mut app = render_fixture();
    press(&mut app, KeyCode::KeyC);
    click(&mut app, Control::Page(Page::Skills));
    assert!(
        labels(&mut app)
            .iter()
            .any(|label| label == "Back to career")
    );
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Paths);
    app.world_mut()
        .resource_mut::<PanelNavigation>()
        .navigate(Page::Bag);
    app.world_mut()
        .resource_mut::<StorageAccess>()
        .open("locker.work.loan-cart".into(), None);
    let control = app.world_mut().spawn(Control::Page(Page::Journal)).id();
    app.world_mut().trigger(Activate { entity: control });
    app.update();
    assert_eq!(press(&mut app, KeyCode::Escape), Page::World);
    assert!(!app.world().resource::<StorageAccess>().is_open());
}

#[test]
fn releasing_work_previews_custody_and_can_be_canceled_without_a_request() {
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let (mut panel_navigation, state) = packed_bag(&data);
    let item = state.career.cargo().unwrap();
    let name = item.kind.name(&data).to_owned();
    let id = item.id;
    panel_navigation.navigate(Page::Journal);
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(panel_navigation).insert_resource(state);
    app.update();
    click(&mut app, Control::Review(CareerAction::Release));
    assert!(
        labels(&mut app)
            .iter()
            .any(|s| s.contains(&name) && s.contains("Returned"))
    );
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Journal);
    let panel_navigation = app.world().resource::<PanelNavigation>();
    assert!(
        app.world()
            .resource::<ReviewState>()
            .current(panel_navigation)
            .is_none()
    );
    let state = app.world().resource::<GameplayState>();
    assert!(state.pending.is_none());
    assert_eq!(state.career.cargo().unwrap().id, id);
}

#[test]
fn gameplay_plugins_share_the_session_and_reset_on_exit() {
    use crate::{
        assets::ClientAssets, flow::Screen, input::PlayerInput, inventory::Choice,
        quests::Tracking, session::Session,
    };
    use bevy::{
        input_focus::InputFocus, state::app::StatesPlugin, window::PrimaryWindow,
        world_serialization::WorldAsset,
    };

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin, root.asset_plugin()))
        .insert_resource(root)
        .insert_resource(data)
        .init_asset::<WorldAsset>()
        .init_asset::<AnimationGraph>()
        .init_asset::<AnimationClip>()
        .init_asset::<Image>()
        .init_asset::<Font>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<KeyBindings>()
        .init_resource::<PlayerInput>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<PendingInteraction>()
        .init_resource::<InputFocus>()
        .init_resource::<Session>()
        .insert_state(Screen::Gameplay);
    ClientAssets::install(&mut app).unwrap();
    app.add_plugins(GameplayPlugin);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    let (mut panel_navigation, state) = packed_bag(app.world().resource::<GameData>());
    let id = state
        .career
        .inventory
        .slot(civic_game::Location::Bag)
        .unwrap()
        .id;
    panel_navigation.navigate(Page::Bag);
    app.insert_resource(panel_navigation).insert_resource(state);
    app.update();
    click(&mut app, Choice::Item(id));
    click(&mut app, Choice::Move(id));
    assert!(labels(&mut app).iter().any(|s| s == "Cancel move"));
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Bag);
    assert!(!labels(&mut app).iter().any(|s| s == "Cancel move"));
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyM), Page::Map);
    app.world_mut().resource_mut::<Tracking>().guide_to(STUDENT);
    app.world_mut()
        .resource_mut::<NextState<Screen>>()
        .set(Screen::Title);
    app.update();
    let world = app.world_mut();
    assert!(!world.resource::<PanelNavigation>().open());
    assert!(world.resource::<Tracking>().guide().is_none());
    assert_eq!(world.query::<&PanelRoot>().iter(world).count(), 0);
    assert!(!world.resource::<GameplayInputBlocked>().is_blocked());
}
