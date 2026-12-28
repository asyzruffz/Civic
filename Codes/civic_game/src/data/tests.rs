use super::*;
use crate::{AssetRoot, Assignment, Profession, Story};
use std::mem;

#[test]
fn rejects_duplicate_contacts_unknown_destinations_and_invalid_story_links() {
    let mut data = GameData::load(&AssetRoot::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../fixtures"
    )))
    .unwrap();
    let key = data.rules.contacts[0].key.clone();
    let original = mem::replace(&mut data.rules.contacts[1].key, key);
    assert!(data.validate().unwrap_err().contains("duplicate contact"));
    data.rules.contacts[1].key = original;
    let p = data.professions.get_mut(&Profession(0)).unwrap();
    let original = mem::replace(&mut p.route[0], "nowhere".into());
    assert!(data.validate().unwrap_err().contains("Profession(0)"));
    data.professions.get_mut(&Profession(0)).unwrap().route[0] = original;
    data.stories.get_mut(&Story(0)).unwrap().steps[1] = Profession(12);
    assert!(data.validate().unwrap_err().contains("Story(0)"));
}

#[test]
fn rejects_impossible_turn_budgets_and_reward_overflow() {
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../fixtures/harbor"));
    let mut data = GameData::load(&root).unwrap();
    data.rules.balance.slots = Assignment::MAX_SLOTS + 1;
    assert!(data.validate().unwrap_err().contains("slots"));
    data.rules.balance.slots = 1;
    data.rules.balance.master = data.rules.balance.expert;
    assert!(data.validate().unwrap_err().contains("milestones"));
    data.rules.balance.master += 1;
    data.rules.story_bonus = u32::MAX;
    assert!(data.validate().unwrap_err().contains("rewards"));
}

#[test]
fn rejects_a_broken_custody_chain_or_a_response_on_a_physical_route() {
    let root = AssetRoot::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Assets"));
    let mut data = GameData::load(&root).unwrap();
    let index = data
        .rules
        .sites
        .iter()
        .position(|s| s.key == "work.sorting-mat")
        .unwrap();
    data.rules.sites[index].needs = "meal".into();
    assert!(data.validate().unwrap_err().contains("work.sorting-mat"));
    data.rules.sites[index].needs = "satchel".into();
    data.rules.sites[index].task = crate::Task::Response;
    assert!(data.validate().unwrap_err().contains("work.sorting-mat"));
}
