use super::*;
use crate::{AssetRoot, Career, CareerAction, CareerError, GameData, Profession, Stroke};
use BagAction::*;
use Location::*;
use std::sync::OnceLock;

fn catalog() -> GameData {
    GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Assets"
    )))
    .unwrap()
}

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(catalog)
}

fn transfer(c: &mut Career, action: BagAction) -> Result<(), CareerError> {
    c.apply(
        data(),
        CareerAction::Bag {
            revision: c.inventory.revision(),
            action,
        },
        0,
        0,
    )
}

fn work(c: &mut Career, input: Stroke) -> Result<(), CareerError> {
    c.apply(
        data(),
        CareerAction::Operate {
            step: c.job.as_ref().unwrap().done,
            input,
        },
        0,
        0,
    )
}

fn fill(c: &mut Career, n: usize) {
    for _ in 0..n {
        c.inventory
            .create(Kind::Goods("ticket".into()), Bag, Owner::Personal);
    }
}

#[test]
fn fills_partial_stacks_first_and_rejects_an_overflow_without_charge() {
    let mut c = Career::new(Profession(0));
    c.credits = 40;
    fill(&mut c, 10);
    transfer(&mut c, Buy(9)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 11);
    transfer(&mut c, Buy(2)).unwrap();
    transfer(&mut c, Buy(1)).unwrap();
    let labels: Vec<_> = c
        .inventory
        .items()
        .filter(|i| i.kind == Kind::Goods("labels".into()))
        .map(|i| i.quantity)
        .collect();
    assert_eq!(labels, [10, 2]);
    let before = c.clone();
    assert_eq!(
        transfer(&mut c, Buy(9)),
        Err(CareerError::Storage(BagError::Full(Bag, 1)))
    );
    assert_eq!(before, c);
}

#[test]
fn split_respects_capacity_merge_preserves_units_and_full_deposit_clears_pins() {
    let mut c = Career::new(Profession(0));
    c.inventory.add_supply(data(), "labels", 9, Bag).unwrap();
    let id = c.inventory.slot(Bag).unwrap().id;
    transfer(&mut c, Pin(id)).unwrap();
    transfer(&mut c, Draw(id)).unwrap();
    transfer(&mut c, Split(id, 4)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 2);
    let other = c.inventory.items().find(|i| i.id != id).unwrap().id;
    transfer(&mut c, Merge(other)).unwrap();
    assert_eq!(c.inventory.get(id).unwrap().quantity, 9);
    fill(&mut c, 11);
    let before = c.clone();
    assert!(transfer(&mut c, Split(id, 2)).is_err());
    assert_eq!(c, before);
    transfer(&mut c, Deposit(id, 9)).unwrap();
    assert!(c.inventory.held().is_none());
    assert!(!c.inventory.get(id).unwrap().pinned);
    assert!(
        c.apply(
            data(),
            CareerAction::Bag {
                revision: 0,
                action: Withdraw(id, 1)
            },
            0,
            0
        )
        .is_err()
    );
    assert_eq!(c.inventory.get(id).unwrap().location, Locker);
}

#[test]
fn primary_and_utility_live_outside_the_bag_and_stow_together() {
    let mut c = Career::new(Profession(0));
    transfer(&mut c, Claim).unwrap();
    assert!(transfer(&mut c, Claim).is_err());
    let primary = c.inventory.slot(Locker).unwrap().id;
    transfer(&mut c, Equip(primary)).unwrap();
    let utility = c.inventory.slot(Locker).unwrap().id;
    transfer(&mut c, Equip(utility)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 0);
    fill(&mut c, 11);
    let before = c.inventory.clone();
    assert!(
        c.inventory
            .change_role(data(), Profession(1), None)
            .is_err()
    );
    assert_eq!(c.inventory, before);
    let ticket = c.inventory.slot(Bag).unwrap().id;
    assert!(transfer(&mut c, Equip(ticket)).is_err());
    transfer(&mut c, Deposit(ticket, 1)).unwrap();
    c.inventory
        .change_role(data(), Profession(1), None)
        .unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 12);
    assert!(c.inventory.slot(Utility).is_none() && c.inventory.slot(Primary).is_none());
}

#[test]
fn exact_capacity_packing_and_unpacking_use_the_final_load() {
    let mut c = Career::new(Profession(6));
    let recipe = data()
        .rules
        .items
        .iter()
        .position(|d| d.key == "supply-crate")
        .unwrap() as u16;
    c.inventory.add_supply(data(), "labels", 4, Bag).unwrap();
    c.inventory.add_supply(data(), "fasteners", 6, Bag).unwrap();
    c.inventory
        .create(Kind::Goods("script-case".into()), Bag, Owner::Personal);
    fill(&mut c, 9);
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    transfer(&mut c, Pack(recipe)).unwrap();
    let trunk = c
        .inventory
        .items()
        .find(|i| i.kind == Kind::Goods("supply-crate".into()))
        .unwrap()
        .id;
    transfer(&mut c, Draw(trunk)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).free(), 1);
    fill(&mut c, 1);
    let before = c.clone();
    assert_eq!(
        transfer(&mut c, Unpack(trunk)),
        Err(CareerError::Storage(BagError::Full(Bag, 1)))
    );
    assert_eq!(c, before);
    let last = c.inventory.items().last().unwrap().id;
    transfer(&mut c, Deposit(last, 1)).unwrap();
    transfer(&mut c, Unpack(trunk)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 12);
}

#[test]
fn each_size_uses_one_slot_and_only_loose_supplies_stack() {
    let mut c = Career::new(Profession(0));
    for key in [
        "ticket",
        "meal",
        "script-case",
        "supply-crate",
        "supply-crate",
    ] {
        let id = c
            .inventory
            .create(Kind::Goods(key.into()), Bag, Owner::Personal);
        assert_eq!(c.inventory.get(id).unwrap().stack_limit(data()), 1);
        transfer(&mut c, Deposit(id, 1)).unwrap();
    }
    assert_eq!(c.inventory.space(data(), Locker).used, 5);
    assert_eq!(c.inventory.space(data(), Bag).used, 0);
}

#[test]
fn item_limits_apply_to_purchases_transfers_and_partial_stacks() {
    let mut c = Career::new(Profession(2));
    c.credits = 40;
    transfer(&mut c, Claim).unwrap();
    let portions = c
        .inventory
        .items()
        .filter(|i| i.kind == Kind::Goods("portions".into()))
        .map(|i| (i.id, i.quantity))
        .collect::<Vec<_>>();
    assert_eq!(portions.iter().map(|(_, n)| *n).collect::<Vec<_>>(), [5, 5]);
    assert_eq!(
        transfer(&mut c, Buy(6)),
        Err(CareerError::Storage(BagError::Quantity))
    );
    transfer(&mut c, Buy(4)).unwrap();
    fill(&mut c, 11);
    let before = c.clone();
    assert_eq!(
        transfer(&mut c, Withdraw(portions[0].0, 2)),
        Err(CareerError::Storage(BagError::Full(Bag, 1)))
    );
    assert_eq!(c, before);
    transfer(&mut c, Withdraw(portions[0].0, 1)).unwrap();
    assert_eq!(c.inventory.slot(Bag).unwrap().quantity, 5);
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    let mut musician = Career::new(Profession(1));
    musician.credits = 40;
    transfer(&mut musician, Buy(20)).unwrap();
    transfer(&mut musician, Buy(1)).unwrap();
    assert_eq!(
        musician
            .inventory
            .items()
            .map(|i| i.quantity)
            .collect::<Vec<_>>(),
        [20, 1]
    );
}

#[test]
fn rejects_invalid_stack_limits() {
    let mut d = catalog();
    d.rules
        .items
        .iter_mut()
        .find(|i| i.loose)
        .unwrap()
        .stack_limit = Some(0);
    assert!(d.validate_items().is_err());
    let mut d = catalog();
    d.rules
        .items
        .iter_mut()
        .find(|i| i.sealed)
        .unwrap()
        .stack_limit = Some(2);
    assert!(d.validate_items().is_err());
}

#[test]
fn full_locker_and_nonmatching_ownership_obey_distinct_limits() {
    let mut c = Career::new(Profession(0));
    c.inventory.add_supply(data(), "labels", 4, Bag).unwrap();
    let id = c.inventory.slot(Bag).unwrap().id;
    c.inventory
        .create(Kind::Goods("labels".into()), Bag, Owner::Private);
    c.inventory.add_supply(data(), "labels", 6, Bag).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 2);
    for _ in 0..Inventory::LOCKER {
        c.inventory
            .create(Kind::Goods("slip".into()), Locker, Owner::Personal);
    }
    let before = c.clone();
    assert_eq!(
        transfer(&mut c, Deposit(id, 1)),
        Err(CareerError::Storage(BagError::Full(Locker, 1)))
    );
    assert_eq!(c, before);
}

#[test]
fn behind_a_failed_pickup_the_private_item_and_loan_have_one_holder() {
    let mut c = Career::new(Profession(0));
    fill(&mut c, 12);
    c.apply(data(), CareerAction::Practice, 0, 0).unwrap();
    let before = c.clone();
    assert_eq!(
        work(&mut c, Stroke::Use),
        Err(CareerError::Storage(BagError::Full(Bag, 1)))
    );
    assert_eq!(c, before);
    let spare = c.inventory.slot(Bag).unwrap().id;
    transfer(&mut c, Deposit(spare, 1)).unwrap();
    work(&mut c, Stroke::Use).unwrap();
    let id = c.cargo().unwrap().id;
    let slot = c.cargo().unwrap().slot_index.unwrap();
    for op in [
        Recycle(id, 1),
        Deposit(id, 1),
        Unpack(id),
        Equip(id),
        place(id, Locker, 1),
        place(spare, Bag, slot),
    ] {
        assert!(transfer(&mut c, op).is_err());
    }
    transfer(&mut c, Draw(id)).unwrap();
    assert_eq!(
        work(&mut c, Stroke::Down),
        Err(CareerError::Storage(BagError::Hands))
    );
    transfer(&mut c, Draw(id)).unwrap();
    for direction in [Stroke::Down, Stroke::Right, Stroke::Right, Stroke::Up] {
        work(&mut c, direction).unwrap();
    }
    assert_eq!(c.cargo().unwrap().id, id);
    assert_eq!(c.inventory.space(data(), Bag).used, 12);
    work(&mut c, Stroke::Use).unwrap();
    assert!(c.inventory.get(id).is_none());
    assert_eq!(c.report.unwrap().accepted, Some(id));
    assert!(c.inventory.slot(Primary).is_none());
}

#[test]
fn full_bag_can_work_to_a_tray_and_recover_or_spend_reserved_supplies() {
    let mut c = Career::new(Profession(21));
    fill(&mut c, 11);
    c.inventory.add_supply(data(), "fasteners", 1, Bag).unwrap();
    let id = c.inventory.items().last().unwrap().id;
    c.apply(data(), CareerAction::Practice, 0, 0).unwrap();
    assert!(work(&mut c, Stroke::Right).is_err());
    transfer(&mut c, OutputTray).unwrap();
    transfer(&mut c, Offer(id)).unwrap();
    let other = c.inventory.at(Bag, 0).unwrap().id;
    assert!(transfer(&mut c, place(id, Bag, 0)).is_err());
    assert!(transfer(&mut c, place(other, Bag, 11)).is_err());
    transfer(&mut c, Sort).unwrap();
    assert_eq!(c.inventory.at(Bag, 11).unwrap().id, id);
    assert_eq!(c.inventory.space(data(), Bag).reserved, 1);
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    assert!(transfer(&mut c, Recycle(id, 1)).is_err());
    c.apply(data(), CareerAction::Release, 0, 0).unwrap();
    assert_eq!(c.inventory.get(id).unwrap().available(), 1);
    c.apply(data(), CareerAction::Practice, 0, 0).unwrap();
    transfer(&mut c, OutputTray).unwrap();
    transfer(&mut c, Offer(id)).unwrap();
    for input in [Stroke::Right, Stroke::Right, Stroke::Down, Stroke::Down] {
        work(&mut c, input).unwrap();
    }
    assert!(c.inventory.get(id).is_none());
    assert_eq!(c.cargo().unwrap().location, Tray);
    assert_eq!(c.inventory.space(data(), Bag).free(), 1);
    let output = c.cargo().unwrap().id;
    let (placed, _) = c.preview_bag(data(), place(output, Bag, 11)).unwrap();
    assert_eq!(placed.at(Bag, 11).unwrap().id, output);
    let (collected, _) = c.preview_bag(data(), CollectTray).unwrap();
    assert_eq!(collected.space(data(), Bag).free(), 0);
    fill(&mut c, 1);
    let before = c.clone();
    assert_eq!(
        transfer(&mut c, CollectTray),
        Err(CareerError::Storage(BagError::Full(Bag, 1)))
    );
    assert_eq!(c, before);
    let spare = c.inventory.slot(Bag).unwrap().id;
    transfer(&mut c, Deposit(spare, 1)).unwrap();
    transfer(&mut c, CollectTray).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    assert_eq!(c.job.as_ref().unwrap().field.personal_used, 1);
}

#[test]
fn rejects_duplicate_items_nested_packages_and_unknown_work_goods() {
    let mut d = catalog();
    d.rules.items[0].key = d.rules.items[1].key.clone();
    assert!(d.validate_items().is_err());
    let mut d = catalog();
    let package = d
        .rules
        .items
        .iter_mut()
        .find(|i| !i.contents.is_empty())
        .unwrap();
    package.contents[0].0 = "supply-crate".into();
    assert!(d.validate_items().is_err());
    let mut d = catalog();
    d.rules.items.retain(|d| d.key != "mic-kit");
    assert!(d.validate_items().is_err());
}

fn place(id: ItemId, location: Location, index: u16) -> BagAction {
    Place {
        quantity: None,
        id,
        location,
        index,
    }
}

fn portion(id: ItemId, location: Location, index: u16, n: u8) -> BagAction {
    Place {
        id,
        location,
        index,
        quantity: Some(n),
    }
}

#[test]
fn split_to_an_exact_slot_then_merge_a_chosen_amount_preserves_the_source() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    transfer(&mut c, Buy(9)).unwrap();
    let id = c.inventory.at(Bag, 0).unwrap().id;
    transfer(&mut c, Draw(id)).unwrap();
    transfer(&mut c, Pin(id)).unwrap();
    let original = c.clone();
    let action = portion(id, Bag, 10, 4);
    let (preview, _) = c.preview_bag(data(), action).unwrap();
    assert_eq!(c, original);
    transfer(&mut c, action).unwrap();
    assert_eq!(c.inventory, preview);
    assert!(c.inventory.at(Bag, 1).is_none());
    let split = c.inventory.at(Bag, 10).unwrap();
    assert_ne!(split.id, id);
    assert_eq!(split.quantity, 4);
    assert!(!split.pinned);
    let other = split.id;
    transfer(&mut c, portion(id, Bag, 10, 2)).unwrap();
    assert_eq!(c.inventory.at(Bag, 10).unwrap().id, other);
    assert_eq!(c.inventory.at(Bag, 10).unwrap().quantity, 6);
    let held = c.inventory.held().unwrap();
    assert_eq!((held.id, held.quantity, held.slot_index), (id, 3, Some(0)));
    assert!(held.pinned);
}

#[test]
fn split_directly_across_full_storage_and_between_shelves() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    fill(&mut c, 11);
    transfer(&mut c, Buy(9)).unwrap();
    let id = c.inventory.at(Bag, 11).unwrap().id;
    transfer(&mut c, portion(id, Locker, 83, 6)).unwrap();
    let stored = c.inventory.at(Locker, 83).unwrap().id;
    transfer(&mut c, portion(stored, Locker, 22, 4)).unwrap();
    let second = c.inventory.at(Locker, 22).unwrap().id;
    transfer(&mut c, portion(second, Bag, 11, 2)).unwrap();
    assert_eq!(c.inventory.at(Bag, 11).unwrap().quantity, 5);
    assert_eq!(c.inventory.at(Locker, 22).unwrap().quantity, 2);
    assert_eq!(c.inventory.at(Locker, 83).unwrap().quantity, 2);
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    let ticket = c.inventory.at(Bag, 4).unwrap().id;
    transfer(&mut c, Deposit(ticket, 1)).unwrap();
    transfer(&mut c, portion(stored, Bag, 4, 1)).unwrap();
    assert_eq!(c.inventory.at(Bag, 4).unwrap().quantity, 1);
    assert_eq!(c.inventory.at(Locker, 83).unwrap().quantity, 1);
}

#[test]
fn partial_placements_never_swap_overflow_or_spend_reserved_units() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    transfer(&mut c, Claim).unwrap();
    transfer(&mut c, Buy(10)).unwrap();
    transfer(&mut c, Buy(8)).unwrap();
    let id = c.inventory.at(Bag, 0).unwrap().id;
    let other = c.inventory.at(Bag, 1).unwrap().id;
    assert_eq!(c.inventory.portion_limit(data(), id, Bag, 1), Some(2));
    let before = c.clone();
    for action in [
        portion(id, Bag, 2, 0),
        portion(id, Bag, 2, 11),
        portion(id, Bag, 1, 3),
        portion(id, Locker, 0, 1),
        portion(id, Locker, 2, 1),
        portion(id, Bag, 0, 1),
        portion(id, Primary, 0, 1),
        portion(id, Locker, Inventory::LOCKER, 1),
    ] {
        assert!(transfer(&mut c, action).is_err());
        assert_eq!(c, before);
    }
    c.inventory.entry(other).unwrap().reserved = 1;
    let reserved = c.clone();
    for action in [portion(other, Bag, 2, 2), portion(id, Bag, 1, 1)] {
        assert!(transfer(&mut c, action).is_err());
        assert_eq!(c, reserved);
    }
    c.inventory.entry(other).unwrap().reserved = 0;
    c.inventory.entry(other).unwrap().source = "another counter".into();
    assert!(transfer(&mut c, portion(id, Bag, 1, 1)).is_err());
    transfer(&mut c, portion(id, Locker, 83, 10)).unwrap();
    assert_eq!(c.inventory.at(Locker, 83).unwrap().id, id);
    assert!(c.inventory.at(Bag, 0).is_none());
}

#[test]
fn manual_positions_survive_pickups_and_pins_until_sort() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    transfer(&mut c, Buy(9)).unwrap();
    let stack = c.inventory.at(Bag, 0).unwrap().id;
    transfer(&mut c, place(stack, Bag, 11)).unwrap();
    transfer(&mut c, Split(stack, 4)).unwrap();
    let split = c.inventory.at(Bag, 0).unwrap().id;
    transfer(&mut c, place(split, Bag, 7)).unwrap();
    transfer(&mut c, Pin(split)).unwrap();
    transfer(&mut c, Buy(2)).unwrap();
    assert!(c.inventory.at(Bag, 0).is_none());
    assert_eq!(c.inventory.at(Bag, 7).unwrap().id, split);
    assert_eq!(c.inventory.at(Bag, 11).unwrap().quantity, 7);
    transfer(&mut c, Sort).unwrap();
    assert_eq!(c.inventory.at(Bag, 0).unwrap().id, split);
    assert_eq!(c.inventory.at(Bag, 1).unwrap().id, stack);
}

#[test]
fn merge_targets_one_stack_and_preserves_remainder_and_shortcuts() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    transfer(&mut c, Buy(10)).unwrap();
    transfer(&mut c, Buy(6)).unwrap();
    let source = c.inventory.at(Bag, 0).unwrap().id;
    let target = c.inventory.at(Bag, 1).unwrap().id;
    transfer(&mut c, Draw(source)).unwrap();
    transfer(&mut c, Pin(source)).unwrap();
    transfer(&mut c, Split(source, 3)).unwrap();
    transfer(&mut c, place(source, Bag, 1)).unwrap();
    assert_eq!(c.inventory.at(Bag, 0).unwrap().quantity, 3);
    assert_eq!(c.inventory.get(target).unwrap().quantity, 10);
    assert_eq!(c.inventory.held().unwrap().id, source);
    let before = c.clone();
    assert!(transfer(&mut c, place(source, Bag, 1)).is_err());
    assert_eq!(c, before);
    transfer(&mut c, place(source, Bag, 2)).unwrap();
    assert!(c.inventory.at(Bag, 0).is_none());
    let merged = c.inventory.at(Bag, 2).unwrap();
    assert_eq!(merged.quantity, 6);
    assert!(merged.pinned);
    assert_eq!(c.inventory.held().unwrap().id, merged.id);
}

#[test]
fn explicit_locker_drops_keep_stacks_separate_until_combined() {
    let mut c = Career::new(Profession(0));
    c.credits = 30;
    transfer(&mut c, Claim).unwrap();
    transfer(&mut c, Buy(8)).unwrap();
    let labels = c.inventory.at(Bag, 0).unwrap().id;
    let starter = c.inventory.at(Locker, 2).unwrap().id;
    transfer(&mut c, Withdraw(starter, 2)).unwrap();
    transfer(&mut c, place(labels, Locker, 83)).unwrap();
    assert_eq!(c.inventory.at(Locker, 83).unwrap().quantity, 10);
    assert_eq!(c.inventory.at(Locker, 2).unwrap().quantity, 8);
    transfer(&mut c, place(labels, Bag, 9)).unwrap();
    transfer(&mut c, place(labels, Locker, 2)).unwrap();
    assert_eq!(c.inventory.at(Bag, 9).unwrap().quantity, 8);
    assert_eq!(c.inventory.at(Locker, 2).unwrap().quantity, 10);
    assert!(c.inventory.at(Locker, 83).is_none());
}

#[test]
fn swaps_in_full_grids_exchange_exact_positions_and_keep_custody() {
    let mut c = Career::new(Profession(0));
    fill(&mut c, 12);
    transfer(&mut c, Claim).unwrap();
    let gear = c.inventory.at(Locker, 0).unwrap().id;
    transfer(&mut c, place(gear, Locker, 83)).unwrap();
    for _ in 3..Inventory::LOCKER {
        c.inventory
            .create(Kind::Goods("ticket".into()), Locker, Owner::Personal);
    }
    let first = c.inventory.at(Bag, 0).unwrap().id;
    let last = c.inventory.at(Bag, 11).unwrap().id;
    transfer(&mut c, place(last, Bag, 0)).unwrap();
    assert_eq!(c.inventory.at(Bag, 11).unwrap().id, first);
    assert_eq!(c.inventory.space(data(), Locker).free(), 0);
    transfer(&mut c, Draw(last)).unwrap();
    transfer(&mut c, Pin(last)).unwrap();
    transfer(&mut c, place(gear, Bag, 0)).unwrap();
    assert_eq!(c.inventory.at(Bag, 0).unwrap().id, gear);
    assert_eq!(c.inventory.at(Locker, 83).unwrap().id, last);
    assert!(!c.inventory.get(last).unwrap().pinned);
    assert!(c.inventory.held().is_none());
    transfer(&mut c, Equip(gear)).unwrap();
    transfer(&mut c, place(first, Bag, 0)).unwrap();
    transfer(&mut c, place(gear, Bag, 11)).unwrap();
    assert_eq!(c.inventory.at(Bag, 11).unwrap().id, gear);
}

#[test]
fn stale_or_invalid_destinations_leave_the_layout_untouched() {
    let mut c = Career::new(Profession(0));
    transfer(&mut c, Claim).unwrap();
    let id = c.inventory.at(Locker, 0).unwrap().id;
    let revision = c.inventory.revision();
    transfer(&mut c, place(id, Bag, 4)).unwrap();
    let before = c.clone();
    for (location, index) in [
        (Bag, 4),
        (Bag, Inventory::BAG),
        (Locker, Inventory::LOCKER),
        (Bag, u16::MAX),
        (Primary, 0),
    ] {
        assert!(transfer(&mut c, place(id, location, index)).is_err());
    }
    assert_eq!(
        c.apply(
            data(),
            CareerAction::Bag {
                revision,
                action: place(id, Bag, 0)
            },
            0,
            0
        ),
        Err(CareerError::Storage(BagError::Stale))
    );
    assert_eq!(before, c);
}
