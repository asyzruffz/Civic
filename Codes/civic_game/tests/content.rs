use civic_game::{
    AssetRoot, Career, CareerAction, CareerError, GameData, Kit, Move, Profession, Rank,
    SceneCatalog, Skill, Story,
};
use std::path::Path;

#[test]
fn a_replacement_pack_controls_startup_offers_choices_and_settlement() {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("../fixtures/config.ron");
    let root = AssetRoot::from_config(&config).unwrap();
    let scenes = SceneCatalog::load(root.path()).unwrap();
    let data = GameData::load(&root).unwrap();
    assert_eq!(scenes.default_location(), "port");
    let mut career = Career::new(data.rules.starter);
    let pilot = Profession(700);
    assert_eq!(career.offers(&data).collect::<Vec<_>>(), [pilot]);
    for action in [
        CareerAction::Switch(Profession(0)),
        CareerAction::Begin(Profession(0), Kit::Loan),
    ] {
        assert_eq!(career.apply(&data, action, 0, 0), Err(CareerError::Locked));
    }
    career
        .apply(&data, CareerAction::Begin(pilot, Kit::Loan), 0, 3)
        .unwrap();
    let job = career.job.as_ref().unwrap();
    assert_eq!(job.cue, Some(1));
    assert_eq!(job.destination(&data), "dock");
    assert_eq!(job.deadline, 45);
    assert!(
        career
            .apply(&data, CareerAction::Work(Move::Respond(2)), 0, 0)
            .is_err()
    );
    for action in [Move::Respond(1), Move::Close] {
        career
            .apply(&data, CareerAction::Work(action), 0, 0)
            .unwrap();
    }
    assert_eq!(career.quests.handoffs(Story(91)), &[pilot]);
    assert_eq!(career.report.as_ref().unwrap().story_bonus, 7);
    assert_eq!((career.xp, career.credits, career.reputation), (17, 24, 4));
    assert_eq!(career.rank(&data, pilot), Rank::Skilled);
    let skill = Skill::pair(pilot)[0];
    career
        .apply(&data, CareerAction::Train(skill), 0, 0)
        .unwrap();
    assert_eq!(career.credits, 16);
}

#[test]
fn catalog_accepts_a_relative_pack_directory() {
    let scenes = SceneCatalog::load(Path::new("../fixtures/harbor")).unwrap();
    assert_eq!(scenes.default_location(), "port");
}
