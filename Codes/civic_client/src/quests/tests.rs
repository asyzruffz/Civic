use super::{QuestsPlugin, Tracking, actions};
use crate::{
    career::{self, OpenBoard, OpenVisit},
    interface::fixtures::*,
    inventory::Selection,
    panels::{Control, Page, PanelNavigation},
    quests,
    session::GameplayState,
};
use bevy::prelude::*;
use civic_game::{Career, CareerAction, Kit};

#[test]
fn quests_track_without_other_gameplay_features() {
    let mut app = standalone_fixture();
    app.add_plugins(QuestsPlugin);
    app.world_mut()
        .resource_mut::<PanelNavigation>()
        .navigate(Page::Journal);
    let button = app.world_mut().spawn(actions::Choice::Guide(STUDENT)).id();
    app.world_mut()
        .trigger(bevy::ui_widgets::Activate { entity: button });
    assert_eq!(app.world().resource::<Tracking>().guide(), Some(STUDENT));
    assert!(!app.world().resource::<PanelNavigation>().open());
    app.update();
    assert!(!app.world().contains_resource::<Selection>());
}

#[test]
fn tracked_story_guides_the_board_and_only_earned_professions_are_revealed() {
    use civic_game::{Move, Outcome, Story};

    let mut app = render_fixture();
    let mut state = app.world_mut().resource_mut::<GameplayState>();
    for role in [STUDENT, MUSICIAN, MUSICIAN] {
        state
            .career
            .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
            .unwrap();
        while let Some(job) = &state.career.job {
            let choice = if job.outcome() == Outcome::Full {
                Move::Close
            } else {
                job.cue.map_or(Move::Inspect, Move::Respond)
            };
            state
                .career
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
    click(&mut app, career::Choice::Tier(0));
    assert!(!labels(&mut app).iter().any(|s| s == "Musician"));
    press(&mut app, KeyCode::KeyJ);
    click(&mut app, quests::Choice::Track(Story(0)));
    press(&mut app, KeyCode::Escape);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .reset_all();
    app.world_mut().trigger(OpenBoard);
    app.update();
    assert_eq!(app.world().resource::<career::Browse>().selected, ACTOR);
    assert!(!labels(&mut app).iter().any(|s| s.contains("Actor")));
    click(&mut app, quests::Choice::Guide(ACTOR));
    let snapshot = app.world().resource::<GameplayState>().career.clone();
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
fn journal_is_read_only_and_field_actions_require_the_matching_visit() {
    use civic_game::Move;

    let mut app = render_fixture();
    let mut snapshot = Career::new(data().rules.starter);
    let role = STUDENT;
    snapshot
        .apply(data(), CareerAction::Begin(role, Kit::Loan), 0, 0)
        .unwrap();
    app.world_mut().resource_mut::<GameplayState>().career = snapshot.clone();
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
