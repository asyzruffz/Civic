use super::{
    controls::*,
    desk::{CareerRoot, Control, Desk, Page, tier_roles},
    layout::render,
};
use crate::{
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
    interaction::PendingInteraction,
    session::Session,
};
use bevy::{
    input_focus::InputFocus, prelude::*, text::FontCx, ui_widgets::Activate, window::PrimaryWindow,
};
use civic_game::{AssetRoot, Career, CareerAction, GameData, Kit, Profession};
use civic_ui::{Tooltip as UiTooltip, UiAssets};
use std::sync::OnceLock;

const STUDENT: Profession = Profession(0);
const MUSICIAN: Profession = Profession(1);
const COOK: Profession = Profession(2);
const ACTOR: Profession = Profession(7);

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fixtures"
        )))
        .unwrap()
    })
}

fn fixture() -> App {
    fixture_for(
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../fixtures"
        )))
        .unwrap(),
    )
}

fn fixture_for(catalog: GameData) -> App {
    let mut app = App::new();
    app.insert_resource(Desk::new(&catalog))
        .insert_resource(catalog)
        .init_resource::<KeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<GameplayInputBlocked>()
        .init_resource::<PendingInteraction>()
        .init_resource::<InputFocus>()
        .add_observer(open_board)
        .add_observer(open_visit)
        .add_systems(Update, keyboard);
    app.world_mut().spawn((
        Window {
            focused: true,
            ..default()
        },
        PrimaryWindow,
    ));
    app
}

#[test]
fn board_and_shortcut_block_gameplay_until_escape_and_reset_on_exit() {
    let mut app = fixture();
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Desk>().page, Page::Board);
    app.update();
    assert!(
        app.world()
            .resource::<GameplayInputBlocked>()
            .contains(InputBlocker::Career)
    );
    app.world_mut()
        .resource_mut::<Desk>()
        .career
        .apply(data(), CareerAction::Begin(STUDENT, Kit::Loan), 0, 0)
        .unwrap();
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.update();
    assert!(!app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(app.world().resource::<Desk>().career.job.is_some());
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.clear();
    keys.press(KeyCode::KeyC);
    app.update();
    assert_eq!(app.world().resource::<Desk>().page, Page::Paths);
    let root = app.world_mut().spawn(CareerRoot).id();
    app.add_systems(PostUpdate, cleanup);
    app.update();
    assert!(app.world().resource::<Desk>().career.job.is_none());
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
    assert!(!app.world().resource::<Desk>().open());
    app.world_mut()
        .resource_mut::<GameplayInputBlocked>()
        .set(InputBlocker::Dialogue, false);
    app.world_mut().resource_mut::<PendingInteraction>().0 = Some(1);
    app.update();
    assert!(!app.world().resource::<Desk>().open());
}

fn press(app: &mut App, key: KeyCode) -> Page {
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(key);
    app.update();
    app.world().resource::<Desk>().page
}

#[test]
fn shortcuts_open_distinct_pages_and_keep_the_current_profession() {
    let mut app = fixture();
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(
        app.world()
            .resource::<Desk>()
            .selected
            .profile(data())
            .stage,
        0
    );
    app.world_mut().resource_mut::<Desk>().selected = MUSICIAN;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<Desk>().selected, STUDENT);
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
fn reviewing_skills_from_board_keeps_offer_and_kit_and_returning_during_work_resumes() {
    let mut app = fixture();
    let mut desk = app.world_mut().resource_mut::<Desk>();
    assert_eq!(
        desk.career.offers(data()).collect::<Vec<_>>(),
        vec![STUDENT]
    );
    use civic_game::Move::*;
    desk.career
        .apply(data(), CareerAction::Begin(STUDENT, Kit::Loan), 0, 0)
        .unwrap();
    for action in [Respond(0), Inspect, Respond(1), Close] {
        desk.career
            .apply(data(), CareerAction::Work(action), 0, 0)
            .unwrap();
    }
    assert_eq!(desk.career.offers(data()).count(), 7);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Desk>().selected, MUSICIAN);
    let mut desk = app.world_mut().resource_mut::<Desk>();
    desk.kit = Kit::Compact;
    desk.selected = COOK;
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Preparation);
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Board);
    let desk = app.world().resource::<Desk>();
    assert_eq!((desk.selected, desk.kit), (COOK, Kit::Compact));
    app.world_mut()
        .resource_mut::<Desk>()
        .career
        .apply(data(), CareerAction::Begin(COOK, Kit::Compact), 0, 0)
        .unwrap();
    assert_eq!(press(&mut app, KeyCode::Escape), Page::World);
    app.world_mut().trigger(OpenBoard);
    assert_eq!(app.world().resource::<Desk>().page, Page::Journal);
    assert_eq!(press(&mut app, KeyCode::KeyK), Page::Skills);
    assert_eq!(app.world().resource::<Desk>().selected, COOK);
    assert_eq!(press(&mut app, KeyCode::KeyC), Page::Paths);
    assert_eq!(app.world().resource::<Desk>().selected, STUDENT);
}

fn render_fixture() -> App {
    with_renderer(fixture())
}

fn with_renderer(mut app: App) -> App {
    app.add_plugins((MinimalPlugins, AssetPlugin::default()))
        .init_asset::<Image>()
        .init_resource::<UiAssets>()
        .init_resource::<Session>()
        .add_observer(activate)
        .add_systems(PostUpdate, render);
    app
}

fn labels(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    world
        .query::<&Text>()
        .iter(world)
        .map(|t| t.0.clone())
        .collect()
}

fn click(app: &mut App, control: Control) {
    let world = app.world_mut();
    let target = world
        .query::<(Entity, &Control)>()
        .iter(world)
        .find(|(_, c)| **c == control)
        .unwrap()
        .0;
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world.trigger(Activate { entity: target });
    app.update();
}

#[test]
fn foundation_stands_alone_and_locked_cards_have_no_preview_or_action() {
    let mut app = render_fixture();
    press(&mut app, KeyCode::KeyC);
    let foundation = labels(&mut app);
    assert!(foundation.iter().any(|s| s == "Student"));
    assert!(
        !foundation
            .iter()
            .any(|s| s == "Locked" || s == "Close" || s.contains("Esc"))
    );
    for tier in 1..=3 {
        click(&mut app, Control::Tier(tier));
        let text = labels(&mut app);
        assert_eq!(
            text.iter().filter(|s| *s == "Locked").count(),
            tier_roles(data(), tier).count()
        );
        for role in tier_roles(data(), tier) {
            let profile = role.profile(data());
            assert!(!text.iter().any(|s| s.contains(&profile.name)
                || s.contains(&profile.placement)
                || s.contains(&profile.job)));
        }
        let world = app.world_mut();
        assert!(
            !world
                .query::<&Control>()
                .iter(world)
                .any(|c| matches!(c, Control::Select(_)))
        );
        assert_eq!(world.query::<&UiTooltip>().iter(world).count(), 0);
    }
}

#[test]
fn tracked_story_guides_the_board_and_only_earned_professions_are_revealed() {
    use civic_game::{Move, Outcome, Story};
    let mut app = render_fixture();
    let mut desk = app.world_mut().resource_mut::<Desk>();
    for role in [STUDENT, MUSICIAN, MUSICIAN] {
        desk.career
            .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
            .unwrap();
        while let Some(job) = &desk.career.job {
            let choice = if job.outcome() == Outcome::Full {
                Move::Close
            } else {
                job.cue.map_or(Move::Inspect, Move::Respond)
            };
            desk.career
                .apply(data(), CareerAction::Work(choice), 0, 0)
                .unwrap();
        }
    }
    press(&mut app, KeyCode::KeyC);
    let paths = labels(&mut app);
    assert!(paths.iter().any(|s| s == "Musician"));
    assert!(
        !paths
            .iter()
            .any(|s| s.contains("Actor") || s.contains("Cook"))
    );
    click(&mut app, Control::Tier(0));
    assert!(!labels(&mut app).iter().any(|s| s == "Musician"));
    press(&mut app, KeyCode::KeyJ);
    click(&mut app, Control::Track(Story(0)));
    press(&mut app, KeyCode::Escape);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut().trigger(OpenBoard);
    app.update();
    assert_eq!(app.world().resource::<Desk>().selected, ACTOR);
    assert!(!labels(&mut app).iter().any(|s| s.contains("Actor")));
    click(&mut app, Control::Guide(ACTOR));
    let snapshot = app.world().resource::<Desk>().career.clone();
    app.world_mut().trigger(OpenVisit {
        key: ACTOR.profile(data()).contact.clone(),
        offers: vec![ACTOR],
        career: Box::new(snapshot),
    });
    app.update();
    click(&mut app, Control::Page(Page::Preparation));
    assert!(!labels(&mut app).iter().any(|s| s.contains("Actor")));
}

#[test]
fn tier_buttons_align_at_minimum_and_default_window_sizes() {
    use bevy::{
        app::{HierarchyPropagatePlugin, PropagateSet},
        camera::{ComputedCameraValues, RenderTargetInfo},
        ui::{ui_layout_system, ui_surface::UiSurface, update::propagate_ui_target_cameras},
    };
    for (width, height, columns) in [(960, 640, 2), (1440, 900, 4)] {
        let mut app = render_fixture();
        app.init_resource::<UiScale>()
            .init_resource::<UiSurface>()
            .init_resource::<FontCx>()
            .init_resource::<RemSize>()
            .add_plugins(HierarchyPropagatePlugin::<ComputedUiRenderTargetInfo>::new(
                PostUpdate,
            ))
            .add_systems(PostUpdate, propagate_ui_target_cameras.after(render))
            .configure_sets(
                PostUpdate,
                PropagateSet::<ComputedUiRenderTargetInfo>::default()
                    .after(propagate_ui_target_cameras)
                    .before(ui_layout_system),
            )
            .add_systems(PostUpdate, ui_layout_system);
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .resolution
            .set(width as f32, height as f32);
        world.spawn((
            Camera2d,
            Camera {
                computed: ComputedCameraValues {
                    target_info: Some(RenderTargetInfo {
                        physical_size: UVec2::new(width, height),
                        scale_factor: 1.,
                    }),
                    ..default()
                },
                ..default()
            },
        ));
        press(&mut app, KeyCode::KeyC);
        click(&mut app, Control::Tier(1));
        let world = app.world_mut();
        let mut tabs = world
            .query::<(&Control, &ComputedNode, &UiGlobalTransform)>()
            .iter(world)
            .filter_map(|(c, n, t)| {
                if let Control::Tier(i) = c {
                    Some((*i, n.size(), t.translation))
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        tabs.sort_by_key(|tab| tab.0);
        assert_eq!(tabs.len(), 4);
        for row in tabs.chunks(columns) {
            assert!(row[0].1.x >= 105. && row[0].1.y >= 42., "{tabs:?}");
            for pair in row.windows(2) {
                let [(_, a, p), (_, b, q)] = pair else {
                    unreachable!()
                };
                assert_eq!(p.y, q.y);
                assert!((a.x - b.x).abs() <= 1.);
                assert!((q.x - p.x - (a.x + b.x) / 2. - 10.).abs() <= 1.);
            }
        }
    }
}

#[test]
fn journal_is_read_only_and_field_actions_require_the_matching_visit() {
    use civic_game::Move;
    let mut app = render_fixture();
    let mut snapshot = Career::new(data().rules.starter);
    let role = STUDENT;
    snapshot
        .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
        .unwrap();
    app.world_mut().resource_mut::<Desk>().career = snapshot.clone();
    press(&mut app, KeyCode::KeyJ);
    let work = |app: &mut App| {
        let world = app.world_mut();
        world
            .query::<&Control>()
            .iter(world)
            .filter_map(|c| match c {
                Control::Submit(CareerAction::Work(choice)) => Some(*choice),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(work(&mut app).is_empty());
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    let destination = snapshot.job.as_ref().unwrap().destination(data());
    app.world_mut().trigger(OpenVisit {
        key: destination.to_owned(),
        offers: vec![],
        career: Box::new(snapshot.clone()),
    });
    app.update();
    assert!(work(&mut app).contains(&Move::Respond(0)));
    assert!(!work(&mut app).contains(&Move::Close));
    app.world_mut().trigger(OpenVisit {
        key: role.profile(data()).contact.clone(),
        offers: vec![],
        career: Box::new(snapshot),
    });
    app.update();
    assert_eq!(work(&mut app), vec![Move::Close]);
}

#[test]
fn replacement_pack_drives_board_text_and_rewards() {
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/harbor"));
    let mut app = with_renderer(fixture_for(GameData::load(&root).unwrap()));
    app.world_mut().trigger(OpenBoard);
    app.update();
    assert_eq!(app.world().resource::<Desk>().offers, [Profession(700)]);
    let text = labels(&mut app);
    for expected in [
        "Pilot",
        "Captain",
        "17 XP",
        "24 credits",
        "6 practice",
        "0:45",
    ] {
        assert!(
            text.iter().any(|label| label.contains(expected)),
            "{expected} missing from {text:?}"
        );
    }
}

#[test]
fn player_wears_the_active_profession_while_browsing_other_roles() {
    use crate::{
        assets::ClientAssets,
        character::{CharacterSkin, LocallyControlled},
    };
    use bevy::world_serialization::WorldAsset;

    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, root.asset_plugin()))
        .insert_resource(root)
        .insert_resource(Desk::new(&data))
        .init_asset::<WorldAsset>()
        .init_asset::<AnimationGraph>()
        .init_asset::<AnimationClip>()
        .init_asset::<Image>()
        .init_asset::<Font>()
        .add_systems(Update, super::wardrobe::dress_player);
    ClientAssets::install(&mut app).unwrap();
    let assets = &app.world().resource::<ClientAssets>().character;
    let outfits = assets.outfits.clone();
    assert!(data.professions().eq(outfits.keys().copied()));
    let model = WorldAssetRoot(assets.scene.clone());
    let owner = app
        .world_mut()
        .spawn(LocallyControlled {
            camera: Entity::PLACEHOLDER,
        })
        .id();
    let rig = app.world_mut().spawn((ChildOf(owner), model)).id();
    app.world_mut().resource_mut::<Desk>().selected = MUSICIAN;
    for role in data.professions() {
        app.world_mut().resource_mut::<Desk>().career.active = role;
        app.update();
        let worn = app.world().get::<CharacterSkin>(rig).unwrap();
        assert_eq!(worn.0.as_ref(), outfits.get(&role));
        let name = role.profile(&data).name.to_lowercase().replace(' ', "-");
        let path = outfits[&role].path().unwrap().path();
        assert_eq!(
            path,
            std::path::Path::new(&format!("3D/characters/textures/player/{name}.png"))
        );
        assert!(
            app.world()
                .resource::<AssetRoot>()
                .path()
                .join(path)
                .is_file()
        );
    }
}

#[test]
fn stock_follows_confirmed_pickup_and_release() {
    use crate::character::LocallyControlled;
    use civic_game::{InteractionPoint, LocalId, Position, Stroke, VisualKey};
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let mut desk = Desk::new(&data);
    desk.career
        .apply(&data, CareerAction::Practice, 0, 0)
        .unwrap();
    desk.career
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
    app.insert_resource(desk)
        .insert_resource(data)
        .add_systems(Update, super::props::display);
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
    world.resource_scope(|world, mut desk: Mut<Desk>| {
        desk.career
            .apply(world.resource::<GameData>(), CareerAction::Release, 0, 0)
            .unwrap();
    });
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Visibility>(stock), Some(&Visibility::Inherited));
    assert_eq!(world.query::<&VisualKey>().iter(world).count(), 0);
}

#[test]
fn bag_shortcut_blocks_movement_and_station_preview_is_read_only() {
    use super::bag::Choice;
    use civic_game::BagAction;
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let mut app = with_renderer(fixture_for(data));
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::Bag);
    assert!(app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(
        !labels(&mut app)
            .iter()
            .any(|s| s == "Locker" || s == "Station" || s.contains("/ 84"))
    );
    app.world_mut().resource_mut::<Desk>().storage = Some("locker.work.loan-cart".into());
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    assert!(labels(&mut app).iter().any(|s| s == "Personal locker"));
    for shelf in 0..super::slots::SHELVES {
        click(&mut app, Control::Inventory(Choice::Shelf(shelf)));
        let world = app.world_mut();
        let mut cells = world.query::<&super::slots::Cell>();
        for (place, count) in [
            (civic_game::Location::Bag, 12),
            (civic_game::Location::Locker, super::slots::SHELF),
        ] {
            assert_eq!(
                cells
                    .iter(world)
                    .filter(|c| c.zone == super::slots::Zone::Slot(place))
                    .count(),
                count
            );
        }
    }
    app.world_mut().resource_mut::<Desk>().storage = Some("work.loan-cart".into());
    app.update();
    click(
        &mut app,
        Control::Inventory(Choice::Preview(BagAction::Claim)),
    );
    let text = labels(&mut app);
    assert!(
        text.iter().any(|s| s.contains("Locker  3 / 84")),
        "{text:?}"
    );
    assert!(app.world().resource::<Desk>().pending.is_none());
    assert_eq!(
        app.world()
            .resource::<Desk>()
            .career
            .inventory
            .items()
            .count(),
        0
    );
    click(&mut app, Control::Inventory(Choice::Cancel));
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::World);
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::Bag);
    assert!(
        !labels(&mut app)
            .iter()
            .any(|s| s == "Locker" || s == "Station" || s.contains("/ 84"))
    );
}

fn packed_bag(data: &GameData) -> Desk {
    use civic_game::{BagAction, Kind, Stroke};
    let mut desk = Desk::new(data);
    let c = &mut desk.career;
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
    desk
}

#[test]
fn bag_gives_each_stack_and_cargo_one_focusable_slot() {
    use super::slots::Cell;
    use civic_game::{Inventory, Location};
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let data = GameData::load(&root).unwrap();
    let desk = packed_bag(&data);
    let cargo = desk.career.cargo().unwrap();
    let id = cargo.id;
    let name = cargo.kind.name(&data).to_owned();
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(desk);
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::Bag);
    let world = app.world_mut();
    let mut query = world.query::<(Entity, &Cell)>();
    let bag = query
        .iter(world)
        .filter(|(_, c)| c.zone == super::slots::Zone::Slot(Location::Bag))
        .collect::<Vec<_>>();
    assert_eq!(bag.len(), usize::from(Inventory::BAG));
    assert_eq!(bag.iter().filter(|(_, c)| c.item.is_none()).count(), 10);
    let cargo_cells = bag
        .iter()
        .filter(|(_, c)| c.item == Some(id))
        .collect::<Vec<_>>();
    assert_eq!(cargo_cells.len(), 1);
    let entity = cargo_cells[0].0;
    assert!(
        world
            .get::<UiTooltip>(entity)
            .unwrap()
            .message
            .ends_with("1 / 1")
    );
    assert!(
        world
            .get::<bevy::input_focus::tab_navigation::TabIndex>(entity)
            .is_some()
    );
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world.trigger(Activate { entity });
    app.update();
    let text = labels(&mut app);
    assert!(text.iter().any(|s| s.contains(&name)), "{text:?}");
    assert!(text.iter().any(|s| s == "×7"));
    assert!(text.iter().any(|s| s == "Bag  2 / 12"));
    assert!(text.iter().any(|s| s.ends_with("1 / 1")));
    assert!(app.world().resource::<Desk>().pending.is_none());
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
    let mut desk = app.world_mut().resource_mut::<Desk>();
    desk.navigate(Page::Bag);
    desk.storage = Some("locker.work.loan-cart".into());
    desk.follow(Page::Journal);
    desk.back();
    assert_eq!(desk.page, Page::World);
    assert!(desk.storage.is_none());
}

#[test]
fn pointer_drops_preview_whole_stacks_or_one_work_unit_without_mutating_stock() {
    use super::{
        bag::Choice,
        drag,
        slots::{Cell, Zone},
    };
    use bevy::picking::{
        backend::HitData,
        events::Pointer,
        pointer::{Location as PointerLocation, PointerId},
    };
    use civic_game::{BagAction, Location};
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let mut desk = packed_bag(&data);
    desk.navigate(Page::Bag);
    let stock = desk.career.inventory.clone();
    let stack = stock.slot(Location::Bag).unwrap().id;
    let spare = stock.slot(Location::Locker).unwrap().id;
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(desk)
        .add_observer(drag::begin)
        .add_observer(drag::enter)
        .add_observer(drag::leave)
        .add_observer(drag::drop_item);
    let bag = Zone::Slot(Location::Bag);
    let locker = Zone::Slot(Location::Locker);
    for (key, source, destination, id, action) in [
        (
            "locker.work.loan-cart",
            bag,
            locker,
            stack,
            BagAction::Deposit(stack, 7),
        ),
        (
            "locker.work.loan-cart",
            locker,
            bag,
            spare,
            BagAction::Withdraw(spare, 3),
        ),
        (
            "work.sorting-mat",
            bag,
            Zone::Input,
            stack,
            BagAction::Offer(stack),
        ),
        (
            "work.sorting-mat",
            bag,
            bag,
            stack,
            BagAction::Place {
                quantity: None,
                id: stack,
                location: Location::Bag,
                index: 11,
            },
        ),
    ] {
        app.world_mut().resource_mut::<Desk>().storage = Some(key.into());
        app.update();
        let world = app.world_mut();
        let mut cells = world.query::<(Entity, &Cell)>();
        let from = cells
            .iter(world)
            .find(|(_, c)| c.zone == source && c.item == Some(id))
            .unwrap()
            .0;
        let (to, cell) = cells
            .iter(world)
            .find(|(_, c)| {
                c.zone == destination
                    && c.item.is_none()
                    && (source != destination || c.index == Some(11))
            })
            .unwrap();
        let drop_action = match (destination, cell.index) {
            (Zone::Slot(location), Some(index)) => BagAction::Place {
                quantity: None,
                id,
                location,
                index,
            },
            _ => action,
        };
        let pointer = Pointer::new(
            PointerId::Mouse,
            PointerLocation {
                target: bevy::camera::NormalizedRenderTarget::Image(
                    Handle::<Image>::default().into(),
                ),
                position: Vec2::ZERO,
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
        let button = PointerButton::Primary;
        world.trigger(PointerDragStart {
            entity: from,
            pointer: pointer.clone(),
            button,
            hit: hit.clone(),
        });
        world.flush();
        assert!(world.get::<Outline>(to).is_some());
        if source == bag && destination == locker {
            let merge = cells
                .iter(world)
                .find(|(_, c)| c.item == Some(spare))
                .unwrap()
                .0;
            let swap = cells
                .iter(world)
                .find(|(_, c)| c.zone == bag && c.index == Some(1))
                .unwrap()
                .0;
            for (entity, label) in [(merge, "Merge ×7"), (swap, "Swap"), (to, "Move")] {
                world.trigger(PointerDragEnter {
                    entity,
                    pointer: pointer.clone(),
                    button,
                    dragged: from,
                    hit: hit.clone(),
                });
                let (text, node) = world
                    .query_filtered::<(&Text, &Node), With<drag::DropLabel>>()
                    .single(world)
                    .unwrap();
                assert_eq!(text.0, label);
                assert_eq!(node.display, Display::Flex);
                world.trigger(PointerDragLeave {
                    entity,
                    pointer: pointer.clone(),
                    button,
                    dragged: from,
                    hit: hit.clone(),
                });
                assert_eq!(
                    world
                        .query_filtered::<&Node, With<drag::DropLabel>>()
                        .single(world)
                        .unwrap()
                        .display,
                    Display::None
                );
            }
        }
        world.trigger(PointerDragDrop {
            entity: to,
            pointer,
            button,
            dropped: from,
            hit,
        });
        app.update();
        let desk = app.world().resource::<Desk>();
        if source == destination {
            assert_eq!(drop_action, action);
            assert!(desk.pending.is_some());
            assert!(desk.bag.preview.is_none());
            assert_eq!(desk.career.inventory, stock);
            continue;
        }
        assert_eq!(desk.bag.preview, Some((drop_action, stock.revision())));
        assert!(desk.pending.is_none());
        assert_eq!(desk.career.inventory, stock);
        assert_eq!(
            drag::quick(desk, app.world().resource::<GameData>(), id),
            Some(Choice::Preview(action))
        );
        click(&mut app, Control::Inventory(Choice::Cancel));
    }
}

#[test]
fn dragging_a_count_or_shift_dragging_previews_a_portion_at_the_chosen_slot() {
    use super::{
        bag::Choice,
        drag,
        slots::{Cell, Zone},
    };
    use bevy::picking::{
        backend::HitData,
        events::Pointer,
        pointer::{Location as PointerLocation, PointerId},
    };
    use civic_game::{
        BagAction,
        Location::{Bag, Locker},
    };
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let mut desk = packed_bag(&data);
    desk.navigate(Page::Bag);
    let stock = desk.career.inventory.clone();
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(desk)
        .add_observer(drag::begin)
        .add_observer(drag::drop_item);
    for (source, destination, index, shift) in [
        (Bag, Bag, 11, false),
        (Locker, Bag, 0, true),
        (Bag, Locker, 2, false),
        (Locker, Locker, 20, false),
    ] {
        app.world_mut().resource_mut::<Desk>().storage = if source == Bag && destination == Bag {
            None
        } else {
            Some("locker.work.loan-cart".into())
        };
        app.update();
        let item = stock.slot(source).unwrap();
        let world = app.world_mut();
        let mut cells = world.query::<(Entity, &Cell)>();
        let slot = cells
            .iter(world)
            .find(|(_, c)| c.zone == Zone::Slot(source) && c.item == Some(item.id))
            .unwrap()
            .0;
        let to = cells
            .iter(world)
            .find(|(_, c)| c.zone == Zone::Slot(destination) && c.index == Some(index))
            .unwrap()
            .0;
        let from = if shift {
            world
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::ShiftLeft);
            slot
        } else {
            world
                .query::<&Children>()
                .query(world)
                .iter_descendants(slot)
                .find(|e| world.get::<drag::StackHandle>(*e).is_some())
                .unwrap()
        };
        let pointer = Pointer::new(
            PointerId::Mouse,
            PointerLocation {
                target: bevy::camera::NormalizedRenderTarget::Image(
                    Handle::<Image>::default().into(),
                ),
                position: Vec2::ZERO,
            },
        );
        let hit = HitData::new(Entity::PLACEHOLDER, 0., None, None);
        let button = PointerButton::Primary;
        world.trigger(PointerDragStart {
            entity: from,
            pointer: pointer.clone(),
            button,
            hit: hit.clone(),
        });
        world.flush();
        assert!(world.get::<Outline>(to).is_some());
        assert!(
            cells
                .iter(world)
                .filter(|(_, c)| c.zone == Zone::Slot(Bag) && c.index == Some(1))
                .all(|(e, _)| world.get::<Outline>(e).is_none())
        );
        world.trigger(PointerDragDrop {
            entity: to,
            pointer,
            button,
            dropped: from,
            hit,
        });
        app.update();
        let expected = |n| {
            Some((
                BagAction::Place {
                    id: item.id,
                    location: destination,
                    index,
                    quantity: Some(n),
                },
                stock.revision(),
            ))
        };
        let half = item.quantity / 2;
        assert_eq!(app.world().resource::<Desk>().bag.preview, expected(half));
        let visible = labels(&mut app);
        assert!(
            !visible
                .iter()
                .any(|s| s.contains(" reserved") || s.contains(" free") || s.contains("Slot "))
        );
        if source == Locker || destination == Locker {
            assert!(visible.iter().any(|s| s == "Locker  1 / 84"));
        }
        click(&mut app, Control::Inventory(Choice::Portion(half + 1)));
        let desk = app.world().resource::<Desk>();
        assert_eq!(desk.bag.preview, expected(half + 1));
        assert!(desk.pending.is_none());
        assert_eq!(desk.career.inventory, stock);
        click(&mut app, Control::Inventory(Choice::Cancel));
        assert!(app.world().resource::<Desk>().bag.preview.is_none());
    }
}

#[test]
fn selecting_a_destination_on_another_shelf_keeps_the_exact_slot_after_redraw() {
    use super::{
        bag::Choice,
        slots::{Cell, Zone},
    };
    use civic_game::{BagAction, CareerAction, Location};
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let mut desk = packed_bag(&data);
    desk.navigate(Page::Bag);
    desk.storage = Some("locker.work.loan-cart".into());
    let stock = &desk.career.inventory;
    let id = stock.slot(Location::Locker).unwrap().id;
    let revision = stock.revision();
    let action = BagAction::Place {
        quantity: None,
        id,
        location: Location::Locker,
        index: 83,
    };
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(desk);
    app.update();
    let portion = BagAction::Place {
        id,
        location: Location::Locker,
        index: 83,
        quantity: Some(1),
    };
    for choice in [
        Choice::Item(id),
        Choice::Split(id, 1),
        Choice::Shelf(3),
        Choice::Preview(portion),
    ] {
        click(&mut app, Control::Inventory(choice));
    }
    assert_eq!(
        app.world().resource::<Desk>().bag.preview,
        Some((portion, revision))
    );
    click(&mut app, Control::Inventory(Choice::Cancel));
    click(&mut app, Control::Inventory(Choice::Shelf(0)));
    for choice in [
        Choice::Item(id),
        Choice::Move(id),
        Choice::Shelf(3),
        Choice::Preview(action),
    ] {
        click(&mut app, Control::Inventory(choice));
    }
    app.world_mut()
        .resource_scope(|world, mut desk: Mut<Desk>| {
            assert!(desk.pending.take().is_some());
            assert!(desk.bag.moving.is_none());
            desk.career
                .apply(
                    world.resource::<GameData>(),
                    CareerAction::Bag { revision, action },
                    0,
                    0,
                )
                .unwrap();
        });
    app.update();
    let world = app.world_mut();
    assert!(
        world
            .query::<&Cell>()
            .iter(world)
            .any(|cell| cell.zone == Zone::Slot(Location::Locker)
                && cell.index == Some(83)
                && cell.item == Some(id))
    );
}

#[test]
fn map_and_contacts_keep_one_navigation_bar_and_track_real_entities() {
    let mut app = render_fixture();
    let door = app
        .world_mut()
        .spawn((
            civic_game::Position(Vec3::ZERO),
            civic_game::Doorway {
                name: "Learning House".into(),
                pair: "school".into(),
                exit: false,
            },
        ))
        .id();
    assert_eq!(press(&mut app, KeyCode::KeyM), Page::Map);
    let texts = labels(&mut app);
    assert_eq!(texts.iter().filter(|s| s.as_str() == "Map").count(), 1);
    assert!(!texts.iter().any(|s| s == "Close"));
    click(&mut app, Control::TrackPlace(Some(door)));
    assert!(!app.world().resource::<Desk>().open());
    assert!(labels(&mut app).iter().any(|s| s == "Learning House"));
    click(&mut app, Control::Shortcut(Page::Community));
    assert!(labels(&mut app).iter().any(|s| s == "Contacts"));
}

#[test]
fn all_inventory_cells_share_one_scale_at_each_window_size() {
    use civic_ui::career::SlotSize;
    let mut app = with_renderer(fixture_for(
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../Assets"
        )))
        .unwrap(),
    ));
    app.world_mut()
        .resource_scope(|world, mut desk: Mut<Desk>| {
            *desk = packed_bag(world.resource::<GameData>());
            desk.navigate(Page::Bag);
            desk.storage = Some("locker.work.loan-cart".into());
        });
    for (w, h) in [(960, 640), (1440, 900)] {
        let world = app.world_mut();
        world
            .query::<&mut Window>()
            .single_mut(world)
            .unwrap()
            .resolution = (w, h).into();
        app.update();
        let world = app.world_mut();
        let mut count = 0;
        let size = SlotSize::for_window(w as f32, h as f32);
        for (cell, metrics, children) in world
            .query::<(&super::slots::Cell, &SlotSize, &Children)>()
            .iter(world)
        {
            count += 1;
            assert_eq!(*metrics, size);
            let frame = children[0];
            assert_eq!(world.get::<Node>(frame).unwrap().width, px(size.width()));
            if cell.item.is_some() {
                let icon = world.get::<Children>(frame).unwrap()[0];
                assert_eq!(world.get::<Node>(icon).unwrap().width, px(size.icon()));
            }
        }
        assert_eq!(count, 3 + 12 + 21);
    }
}

#[test]
fn releasing_work_previews_custody_and_can_be_canceled_without_a_request() {
    let data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap();
    let mut desk = packed_bag(&data);
    let item = desk.career.cargo().unwrap();
    let name = item.kind.name(&data).to_owned();
    let id = item.id;
    desk.navigate(Page::Journal);
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(desk);
    app.update();
    click(&mut app, Control::Review(CareerAction::Release));
    assert!(
        labels(&mut app)
            .iter()
            .any(|s| s.contains(&name) && s.contains("Returned"))
    );
    assert_eq!(press(&mut app, KeyCode::Escape), Page::Journal);
    let desk = app.world().resource::<Desk>();
    assert!(desk.review.is_none() && desk.pending.is_none());
    assert_eq!(desk.career.cargo().unwrap().id, id);
}

#[test]
fn reviewing_skills_keeps_the_offer_and_selected_kit() {
    let mut app = render_fixture();
    app.world_mut()
        .resource_scope(|world, mut desk: Mut<Desk>| {
            let data = world.resource::<GameData>();
            desk.location = Some(STUDENT.profile(data).contact.clone());
            desk.show_offers(data, vec![STUDENT]);
        });
    app.update();
    click(&mut app, Control::Kit(Kit::Compact));
    click(&mut app, Control::Page(Page::Preparation));
    click(&mut app, Control::Back);
    let desk = app.world().resource::<Desk>();
    assert_eq!(desk.page, Page::Board);
    assert_eq!(desk.selected, STUDENT);
    assert_eq!(desk.kit, Kit::Compact);
}
