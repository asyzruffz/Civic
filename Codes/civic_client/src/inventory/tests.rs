use super::{Choice, InventoryPlugin, Selection, StorageAccess};
use crate::{
    input::GameplayInputBlocked,
    interface::fixtures::*,
    panels::{Page, PanelNavigation},
    quests,
    session::GameplayState,
};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use civic_game::{AssetRoot, GameData};
use civic_ui::Tooltip as UiTooltip;

#[test]
fn storage_grant_expires_on_movement_and_is_ignored_if_a_panel_is_open() {
    use crate::session::{GameplayState, Session, StorageRequested};
    use civic_protocol::{SessionReply, SessionResult};

    let mut app = standalone_fixture();
    app.add_plugins(InventoryPlugin);
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::ZERO);
    let career = app.world().resource::<GameplayState>().career.clone();
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(
                &mut world.resource_mut::<Session>(),
                civic_game::CareerAction::View,
            );
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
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
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(
                &mut world.resource_mut::<Session>(),
                civic_game::CareerAction::View,
            );
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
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
                career: Box::new(career.clone()),
            },
        });
    app.update();
    assert_eq!(app.world().resource::<PanelNavigation>().page, Page::Bag);
    assert!(app.world().resource::<StorageAccess>().is_open());

    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::X);
    app.update();
    assert!(!app.world().resource::<StorageAccess>().is_open());
    assert!(!app.world().resource::<PanelNavigation>().open());
    app.world_mut()
        .resource_mut::<Session>()
        .inject_position(Vec3::ZERO);
    app.update();
    assert!(!app.world().resource::<StorageAccess>().is_open());

    app.world_mut()
        .resource_mut::<PanelNavigation>()
        .navigate(Page::Journal);
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            state.submit(
                &mut world.resource_mut::<Session>(),
                civic_game::CareerAction::View,
            );
        });
    let id = app.world().resource::<GameplayState>().pending.unwrap();
    app.world_mut().trigger(StorageRequested {
        id,
        key: "locker.work.loan-cart".into(),
        position: Vec3::ZERO,
    });
    let mut other = career.clone();
    other.active = civic_game::Profession(1);
    app.world_mut()
        .resource_mut::<Session>()
        .inject_reply(SessionReply {
            id,
            result: SessionResult::Storage {
                key: "locker.work.loan-cart".into(),
                career: Box::new(other),
            },
        });
    app.update();
    assert_eq!(
        app.world().resource::<PanelNavigation>().page,
        Page::Journal
    );
    assert!(!app.world().resource::<StorageAccess>().is_open());
    assert_eq!(app.world().resource::<GameplayState>().career, career);
}

#[test]
fn inventory_operates_without_other_gameplay_features() {
    let mut app = standalone_fixture();
    app.add_plugins(InventoryPlugin);
    let (mut panel_navigation, state) = packed_bag(app.world().resource::<GameData>());
    let id = state
        .career
        .inventory
        .slot(civic_game::Location::Bag)
        .unwrap()
        .id;
    panel_navigation.navigate(Page::Bag);
    app.insert_resource(panel_navigation).insert_resource(state);
    let button = app.world_mut().spawn(Choice::Move(id)).id();
    app.world_mut().trigger(Activate { entity: button });
    app.update();
    assert!(app.world().resource::<Selection>().moving.is_some());
    assert!(!app.world().contains_resource::<quests::Tracking>());
}

fn inventory_data() -> GameData {
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    GameData::load(&root).unwrap()
}

#[test]
fn bag_shortcut_blocks_movement_and_station_preview_is_read_only() {
    use super::{
        selection::Choice,
        slots::{Cell, SHELF, SHELVES, Zone},
    };
    use civic_game::BagAction;

    let data = inventory_data();
    let mut app = with_renderer(fixture_for(data));
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::Bag);
    assert!(app.world().resource::<GameplayInputBlocked>().is_blocked());
    assert!(
        !labels(&mut app)
            .iter()
            .any(|s| s == "Locker" || s == "Station" || s.contains("/ 84"))
    );
    app.world_mut()
        .resource_mut::<StorageAccess>()
        .open("locker.work.loan-cart".into(), None);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.update();
    assert!(labels(&mut app).iter().any(|s| s == "Personal locker"));
    for shelf in 0..SHELVES {
        click(&mut app, Choice::Shelf(shelf));
        let world = app.world_mut();
        let mut cells = world.query::<&Cell>();
        for (place, count) in [
            (civic_game::Location::Bag, 12),
            (civic_game::Location::Locker, SHELF),
        ] {
            assert_eq!(
                cells
                    .iter(world)
                    .filter(|c| c.zone == Zone::Slot(place))
                    .count(),
                count
            );
        }
    }
    app.world_mut()
        .resource_mut::<StorageAccess>()
        .open("work.loan-cart".into(), None);
    app.update();
    click(&mut app, Choice::Preview(BagAction::Claim));
    let text = labels(&mut app);
    assert!(
        text.iter().any(|s| s.contains("Locker  3 / 84")),
        "{text:?}"
    );
    assert!(app.world().resource::<GameplayState>().pending.is_none());
    assert_eq!(
        app.world()
            .resource::<GameplayState>()
            .career
            .inventory
            .items()
            .count(),
        0
    );
    click(&mut app, Choice::Cancel);
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::World);
    assert_eq!(press(&mut app, KeyCode::KeyB), Page::Bag);
    assert!(
        !labels(&mut app)
            .iter()
            .any(|s| s == "Locker" || s == "Station" || s.contains("/ 84"))
    );
}

#[test]
fn bag_gives_each_stack_and_cargo_one_focusable_slot() {
    use super::slots::Cell;
    use civic_game::{Inventory, Location};
    let data = inventory_data();
    let (panel_navigation, state) = packed_bag(&data);
    let cargo = state.career.cargo().unwrap();
    let id = cargo.id;
    let name = cargo.kind.name(&data).to_owned();
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(panel_navigation).insert_resource(state);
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
    assert!(
        app.world()
            .resource::<crate::session::GameplayState>()
            .pending
            .is_none()
    );
}

#[test]
fn pointer_drops_preview_whole_stacks_or_one_work_unit_without_mutating_stock() {
    use super::{
        drag,
        selection::Choice,
        slots::{Cell, Zone},
    };
    use bevy::picking::{
        backend::HitData,
        events::Pointer,
        pointer::{Location as PointerLocation, PointerId},
    };
    use civic_game::{BagAction, Location};
    let data = inventory_data();
    let (mut panel_navigation, state) = packed_bag(&data);
    panel_navigation.navigate(Page::Bag);
    let stock = state.career.inventory.clone();
    let stack = stock.slot(Location::Bag).unwrap().id;
    let spare = stock.slot(Location::Locker).unwrap().id;
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(panel_navigation).insert_resource(state);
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
        app.world_mut()
            .resource_mut::<StorageAccess>()
            .open(key.into(), None);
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
        let state = app.world().resource::<GameplayState>();
        if source == destination {
            assert_eq!(drop_action, action);
            assert!(state.pending.is_some());
            assert!(app.world().resource::<Selection>().preview.is_none());
            assert_eq!(state.career.inventory, stock);
            continue;
        }
        assert_eq!(
            app.world().resource::<Selection>().preview,
            Some((drop_action, stock.revision()))
        );
        assert!(state.pending.is_none());
        assert_eq!(state.career.inventory, stock);
        assert_eq!(
            drag::quick(
                state,
                app.world().resource::<StorageAccess>(),
                app.world().resource::<GameData>(),
                id
            ),
            Some(Choice::Preview(action))
        );
        click(&mut app, Choice::Cancel);
    }
}

#[test]
fn dragging_a_count_or_shift_dragging_previews_a_portion_at_the_chosen_slot() {
    use super::{
        drag,
        selection::Choice,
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

    let data = inventory_data();
    let (mut panel_navigation, state) = packed_bag(&data);
    panel_navigation.navigate(Page::Bag);
    let stock = state.career.inventory.clone();
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(panel_navigation).insert_resource(state);
    for (source, destination, index, shift) in [
        (Bag, Bag, 11, false),
        (Locker, Bag, 0, true),
        (Bag, Locker, 2, false),
        (Locker, Locker, 20, false),
    ] {
        let mut storage = app.world_mut().resource_mut::<StorageAccess>();
        if source == Bag && destination == Bag {
            storage.clear();
        } else {
            storage.open("locker.work.loan-cart".into(), None);
        }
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
        assert_eq!(app.world().resource::<Selection>().preview, expected(half));
        let visible = labels(&mut app);
        assert!(
            !visible
                .iter()
                .any(|s| s.contains(" reserved") || s.contains(" free") || s.contains("Slot "))
        );
        if source == Locker || destination == Locker {
            assert!(visible.iter().any(|s| s == "Locker  1 / 84"));
        }
        click(&mut app, Choice::Portion(half + 1));
        let state = app.world().resource::<GameplayState>();
        assert_eq!(
            app.world().resource::<Selection>().preview,
            expected(half + 1)
        );
        assert!(state.pending.is_none());
        assert_eq!(state.career.inventory, stock);
        click(&mut app, Choice::Cancel);
        assert!(app.world().resource::<Selection>().preview.is_none());
    }
}

#[test]
fn selecting_a_destination_on_another_shelf_keeps_the_exact_slot_after_redraw() {
    use super::{
        selection::Choice,
        slots::{Cell, Zone},
    };
    use civic_game::{BagAction, CareerAction, Location};
    let data = inventory_data();
    let (mut panel_navigation, state) = packed_bag(&data);
    panel_navigation.navigate(Page::Bag);
    let stock = &state.career.inventory;
    let id = stock.slot(Location::Locker).unwrap().id;
    let revision = stock.revision();
    let action = BagAction::Place {
        quantity: None,
        id,
        location: Location::Locker,
        index: 83,
    };
    let mut app = with_renderer(fixture_for(data));
    app.insert_resource(panel_navigation).insert_resource(state);
    app.world_mut()
        .resource_mut::<StorageAccess>()
        .open("locker.work.loan-cart".into(), None);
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
        click(&mut app, choice);
    }
    assert_eq!(
        app.world().resource::<Selection>().preview,
        Some((portion, revision))
    );
    click(&mut app, Choice::Cancel);
    click(&mut app, Choice::Shelf(0));
    for choice in [
        Choice::Item(id),
        Choice::Move(id),
        Choice::Shelf(3),
        Choice::Preview(action),
    ] {
        click(&mut app, choice);
    }
    app.world_mut()
        .resource_scope(|world, mut state: Mut<GameplayState>| {
            assert!(state.pending.take().is_some());
            assert!(world.resource::<Selection>().moving.is_none());
            state
                .career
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
fn all_inventory_cells_share_one_scale_at_each_window_size() {
    use super::slots::Cell;
    use civic_ui::career::SlotSize;

    let mut app = with_renderer(fixture_for(inventory_data()));
    app.world_mut()
        .resource_scope(|world, mut previous: Mut<PanelNavigation>| {
            let (mut panel_navigation, state) = packed_bag(world.resource::<GameData>());
            panel_navigation.navigate(Page::Bag);
            *world.resource_mut::<GameplayState>() = state;
            *previous = panel_navigation;
        });
    app.world_mut()
        .resource_mut::<StorageAccess>()
        .open("locker.work.loan-cart".into(), None);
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
        for (cell, metrics, children) in world.query::<(&Cell, &SlotSize, &Children)>().iter(world)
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
fn snapshot_changes_cancel_stale_moves_and_leaving_the_bag_clears_selection() {
    use super::{Choice, Selection};

    let data = inventory_data();
    let (mut panel_navigation, state) = packed_bag(&data);
    let replacement = GameplayState::new(&data).career;
    let mut app = with_renderer(fixture_for(data));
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
    assert!(app.world().resource::<Selection>().moving.is_some());

    app.world_mut().resource_mut::<GameplayState>().career = replacement;
    app.update();
    let selection = app.world().resource::<Selection>();
    assert!(selection.moving.is_none());
    assert_eq!(
        app.world().resource::<GameplayState>().error,
        Some(civic_game::BagError::Stale.message())
    );
    assert_eq!(press(&mut app, KeyCode::KeyJ), Page::Journal);
    assert!(app.world().resource::<Selection>().item.is_none());
}
