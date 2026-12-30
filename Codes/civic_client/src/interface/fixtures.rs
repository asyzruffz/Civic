//! Shared test setup for gameplay pages and input.
use super::{
    controls::{self, keyboard},
    layout::render,
    review::ReviewState,
};
use crate::{
    atlas,
    career::{self, Browse, open_board, open_visit},
    input::{GameplayInputBlocked, KeyBindings},
    interaction::PendingInteraction,
    inventory::InventoryPlugin,
    panels::{Page, PanelNavigation},
    quests::{self, Tracking},
    session::{GameplayState, Session},
};
use bevy::{
    input_focus::InputFocus, prelude::*, state::app::StatesPlugin, ui_widgets::Activate,
    window::PrimaryWindow,
};
use civic_game::{AssetRoot, Career, CareerAction, GameData, Profession};
use civic_ui::UiAssets;
use std::sync::OnceLock;

pub(crate) const STUDENT: Profession = Profession(0);
pub(crate) const MUSICIAN: Profession = Profession(1);
pub(crate) const COOK: Profession = Profession(2);
pub(crate) const ACTOR: Profession = Profession(7);

pub(crate) fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fixtures"
        )))
        .unwrap()
    })
}

pub(crate) fn fixture() -> App {
    fixture_for(
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fixtures"
        )))
        .unwrap(),
    )
}

/// Common client runtime without gameplay feature plugins.
pub(crate) fn standalone_fixture() -> App {
    use crate::input::PlayerInput;
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, AssetPlugin::default(), StatesPlugin))
        .insert_state(crate::flow::Screen::Gameplay)
        .insert_resource(
            GameData::load(&AssetRoot::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../Assets"
            )))
            .unwrap(),
        )
        .init_asset::<Image>()
        .init_resource::<UiAssets>()
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<PlayerInput>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<InputFocus>()
        .init_resource::<Session>();
    app
}

pub(crate) fn fixture_for(catalog: GameData) -> App {
    let mut app = App::new();
    app.add_plugins(StatesPlugin)
        .insert_state(crate::flow::Screen::Gameplay)
        .insert_resource(PanelNavigation::default())
        .insert_resource(GameplayState::new(&catalog))
        .insert_resource(Browse::new(&catalog))
        .init_resource::<ReviewState>()
        .insert_resource(catalog)
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<PendingInteraction>()
        .init_resource::<InputFocus>()
        .init_resource::<Tracking>()
        .init_resource::<crate::atlas::MapSelection>()
        .add_plugins(InventoryPlugin)
        .add_observer(open_board)
        .add_observer(open_visit)
        .add_observer(career::activate)
        .add_observer(quests::activate)
        .add_observer(atlas::activate)
        .add_systems(
            Update,
            keyboard.before(crate::panels::PanelSystems::Selection),
        );
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

pub(crate) fn press(app: &mut App, key: KeyCode) -> Page {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(key);
    app.update();
    app.world().resource::<PanelNavigation>().page
}

pub(crate) fn render_fixture() -> App {
    with_renderer(fixture())
}

pub(crate) fn with_renderer(mut app: App) -> App {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<UiAssets>()
        .init_resource::<Session>()
        .add_observer(controls::activate)
        .add_systems(
            PostUpdate,
            render.in_set(crate::panels::PanelSystems::Render),
        );
    app
}

pub(crate) fn labels(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect()
}

pub(crate) fn click<C: Component + PartialEq>(app: &mut App, control: C) {
    let world = app.world_mut();
    let target = world
        .query::<(Entity, &C)>()
        .iter(world)
        .find(|(_, c)| **c == control)
        .unwrap()
        .0;
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world.trigger(Activate { entity: target });
    app.update();
}

pub(crate) fn packed_bag(data: &GameData) -> (PanelNavigation, GameplayState) {
    use civic_game::{BagAction, Kind, Stroke};
    let panel_navigation = PanelNavigation::default();
    let mut state = GameplayState::new(data);
    let c = &mut state.career;
    let change = |c: &mut Career, action| {
        c.apply(
            data,
            CareerAction::Bag {
                revision: c.inventory.revision(),
                action,
            },
            0,
            0,
        )
        .unwrap();
    };
    change(c, BagAction::Claim);
    for item in c.inventory.items().cloned().collect::<Vec<_>>() {
        let action = match item.kind {
            Kind::Goods(_) => BagAction::Withdraw(item.id, 7),
            _ => BagAction::Equip(item.id),
        };
        change(c, action);
    }
    let now = civic_game::now_seconds();
    c.apply(data, CareerAction::Practice, now, 0).unwrap();
    c.apply(
        data,
        CareerAction::Operate {
            step: 0,
            input: Stroke::Use,
        },
        now,
        0,
    )
    .unwrap();
    (panel_navigation, state)
}
