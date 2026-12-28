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
    fill(&mut c, 10);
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
    let case = c
        .inventory
        .create(Kind::Goods("script-case".into()), Bag, Owner::Personal);
    transfer(&mut c, Pack(recipe)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    let trunk = c.inventory.items().find(|i| i.id != case).unwrap().id;
    transfer(&mut c, Draw(trunk)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).free(), 0);
    transfer(&mut c, Unpack(trunk)).unwrap();
    assert_eq!(c.inventory.space(data(), Bag).used, 6);
    fill(&mut c, 1);
    let before = c.clone();
    assert!(transfer(&mut c, Pack(recipe)).is_err());
    assert_eq!(c, before);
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
    for _ in 0..84 {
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
    fill(&mut c, 9);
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
    for op in [Recycle(id, 1), Deposit(id, 1), Unpack(id), Equip(id)] {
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
    assert!(transfer(&mut c, CollectTray).is_err());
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
