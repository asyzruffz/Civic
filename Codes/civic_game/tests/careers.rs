use civic_game::{
    AssetRoot, Career, CareerAction::*, CareerError, GameData, Kit::*, Move::*, Outcome,
    Profession, Rank, Skill, Story,
};
use std::{collections::HashSet, sync::OnceLock};

const STUDENT: Profession = Profession(0);
const MUSICIAN: Profession = Profession(1);
const COOK: Profession = Profession(2);
const ACTOR: Profession = Profession(7);
const EVENT_PLANNER: Profession = Profession(8);
const CLERK: Profession = Profession(5);
const JOURNALIST: Profession = Profession(10);
const ENTERTAINER: Profession = Profession(17);
const POLITICIAN: Profession = Profession(23);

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

fn finish(c: &mut Career) {
    while let Some(job) = &c.job {
        let action = if job.outcome() == Outcome::Full {
            Close
        } else {
            job.cue.map_or(Inspect, Respond)
        };
        c.apply(data(), Work(action), 0, 0).unwrap();
    }
    assert_eq!(c.report.as_ref().unwrap().outcome, Outcome::Full);
}

fn full(c: &mut Career, role: Profession) {
    c.apply(data(), Begin(role, Loan), 0, 0).unwrap();
    finish(c);
}

fn start() -> Career {
    let mut c = Career::new(data().rules.starter);
    assert_eq!(c.active, STUDENT);
    assert_eq!(
        c.apply(data(), Begin(MUSICIAN, Loan), 0, 1),
        Err(CareerError::Portfolio)
    );
    full(&mut c, STUDENT);
    assert_eq!(c.xp, 30);
    assert_eq!(
        data()
            .professions()
            .filter(|p| c.eligible(data(), *p).is_ok())
            .count(),
        7
    );
    c
}

#[test]
fn whole_graph_is_reachable_with_basic_actions_and_valid_transfer_targets() {
    let mut c = Career::new(data().rules.starter);
    let mut skills = HashSet::new();
    let mut names = HashSet::new();
    assert_eq!(data().professions().len(), 24);
    for role in data().professions() {
        let profile = role.profile(data());
        assert!(names.insert(&profile.name));
        assert_eq!(profile.predecessors.is_empty(), role == STUDENT);
        for from in &profile.predecessors {
            assert_eq!(from.profile(data()).stage + 1, profile.stage);
            assert_eq!(
                profile.predecessors.iter().filter(|p| *p == from).count(),
                1
            );
        }
        for skill in Skill::pair(role) {
            assert!(skills.insert(skill.name(data())));
            assert!(
                data()
                    .professions()
                    .any(|other| other != role && skill.compatible(data(), other))
            );
        }
        full(&mut c, role);
        assert!(c.unlocked(role));
        assert!(c.report.as_ref().unwrap().placement);
        full(&mut c, role);
        assert!(!c.report.as_ref().unwrap().placement);
        assert_eq!(c.delivered(role), 2);
        assert_eq!(c.active, role);
    }
}

#[test]
fn convergence_accepts_each_incoming_path_and_keeps_a_single_profession() {
    for (first, second) in [(MUSICIAN, ACTOR), (COOK, EVENT_PLANNER)] {
        let mut c = start();
        assert_eq!(c.eligible(data(), second), Err(CareerError::Path));
        full(&mut c, first);
        assert_eq!(c.eligible(data(), second), Err(CareerError::Experience));
        full(&mut c, first);
        full(&mut c, second);
        full(&mut c, second);
        full(&mut c, second);
        full(&mut c, ENTERTAINER);
        let xp = c.xp;
        c.apply(data(), Switch(STUDENT), 0, 0).unwrap();
        assert_eq!(c.xp, xp);
        assert!(c.unlocked(first));
        full(
            &mut c,
            if second == ACTOR {
                EVENT_PLANNER
            } else {
                ACTOR
            },
        );
        assert_eq!(c.delivered(ENTERTAINER), 1);
        assert_eq!(c.practice(ENTERTAINER), 10);
        assert_eq!(
            c.apply(data(), Switch(POLITICIAN), 0, 0),
            Err(CareerError::Locked)
        );
    }
}

#[test]
fn failed_placements_retry_and_learning_cannot_be_farmed() {
    let mut c = start();
    for expected in [5, 0] {
        c.apply(data(), Begin(MUSICIAN, Loan), 0, 0).unwrap();
        c.apply(data(), Work(Respond(0)), 0, 0).unwrap();
        c.apply(data(), Work(Inspect), 0, 0).unwrap();
        c.apply(data(), Work(Close), 0, 0).unwrap();
        let report = c.report.as_ref().unwrap();
        assert_eq!(
            (report.outcome, report.xp, report.credits),
            (Outcome::Deferred, expected, 0)
        );
        assert!(!c.unlocked(MUSICIAN));
    }
    c.apply(data(), Begin(MUSICIAN, Loan), 0, 0).unwrap();
    for m in [Respond(0), Inspect, Respond(1), Close] {
        c.apply(data(), Work(m), 0, 0).unwrap();
    }
    assert_eq!(c.report.as_ref().unwrap().outcome, Outcome::Partial);
    assert_eq!(c.xp, 55);
    assert!(!c.unlocked(MUSICIAN));
    full(&mut c, MUSICIAN);
    assert_eq!(c.xp, 95);
    assert!(c.unlocked(MUSICIAN));
}

#[test]
fn crossing_professions_respects_slot_limit_costs_targets_and_use_count() {
    let mut c = start();
    let [read, encore] = Skill::pair(MUSICIAN);
    assert_eq!(
        c.apply(data(), Equip(read), 0, 0),
        Err(CareerError::Unlearned)
    );
    for _ in 0..3 {
        full(&mut c, MUSICIAN);
    }
    full(&mut c, CLERK);
    let notes = Skill::pair(STUDENT)[0];
    for skill in [read, encore, notes] {
        c.apply(data(), Equip(skill), 0, 0).unwrap();
    }
    assert_eq!(
        c.apply(data(), Equip(read), 0, 0),
        Err(CareerError::Equipped)
    );
    assert_eq!(
        c.apply(data(), Equip(Skill::pair(CLERK)[0]), 0, 0),
        Err(CareerError::Slots)
    );
    c.apply(data(), Begin(ACTOR, Loan), 0, 0).unwrap();
    let initial = c.clone();
    for action in [Remove(read), Switch(CLERK), Train(read), Begin(CLERK, Loan)] {
        assert_eq!(c.apply(data(), action, 0, 0), Err(CareerError::Busy));
    }
    assert_eq!(
        c.apply(data(), Work(Use(notes)), 0, 0),
        Err(CareerError::Incompatible)
    );
    assert_eq!(
        c.apply(data(), Work(Use(read)), 0, 0),
        Err(CareerError::NoHiddenCue)
    );
    assert_eq!(initial, c);
    c.apply(data(), Work(Respond(0)), 0, 0).unwrap();
    let turns = c.job.as_ref().unwrap().turns;
    c.apply(data(), Work(Use(read)), 0, 1).unwrap();
    let job = c.job.as_ref().unwrap();
    assert_eq!((job.turns, job.cue), (turns - 1, Some(2)));
    assert_eq!(
        c.apply(data(), Work(Use(read)), 0, 0),
        Err(CareerError::Spent)
    );
    c.apply(data(), Work(Use(encore)), 0, 0).unwrap();
    assert_eq!(c.job.as_ref().unwrap().turns, turns + 1);
    finish(&mut c);
    c.apply(data(), Remove(read), 0, 0).unwrap();
    assert!(c.learned(data(), read));
    assert!(c.eligible(data(), JOURNALIST).is_ok());
}

#[test]
fn grouped_supplier_requests_require_a_matching_action() {
    let mut c = start();
    full(&mut c, CLERK);
    full(&mut c, COOK);
    let group = Skill::pair(CLERK)[0];
    c.apply(data(), Equip(group), 0, 0).unwrap();
    c.apply(data(), Begin(EVENT_PLANNER, Loan), 0, 0).unwrap();
    c.apply(data(), Work(Use(group)), 0, 0).unwrap();
    c.apply(data(), Work(Respond(1)), 0, 0).unwrap();
    assert_eq!(c.job.as_ref().unwrap().done, 0);
    c.apply(data(), Work(Respond(0)), 0, 0).unwrap();
    assert_eq!(c.job.as_ref().unwrap().done, 1);
    assert!(c.job.as_ref().unwrap().cue.is_some());
    finish(&mut c);
}

#[test]
fn training_costs_once_and_mastery_and_quality_apply_to_future_jobs() {
    let mut c = start();
    let notes = Skill::pair(STUDENT)[0];
    assert_eq!(
        c.apply(data(), Begin(STUDENT, Master), 0, 0),
        Err(CareerError::Mastery)
    );
    assert_eq!(
        c.apply(data(), Train(notes), 0, 0),
        Err(CareerError::Unlearned)
    );
    full(&mut c, STUDENT);
    assert_eq!(c.credits, data().rules.balance.training_cost);
    c.apply(data(), Train(notes), 0, 0).unwrap();
    assert_eq!(c.credits, 0);
    assert_eq!(
        c.apply(data(), Train(notes), 0, 0),
        Err(CareerError::Trained)
    );
    c.apply(data(), Equip(notes), 0, 0).unwrap();
    c.apply(data(), Begin(STUDENT, Compact), 0, 0).unwrap();
    for m in [Respond(0), Use(notes), Respond(1), Polish, Close] {
        c.apply(data(), Work(m), 0, 0).unwrap();
    }
    assert_eq!(c.credits, 65);
    assert!(c.report.as_ref().unwrap().quality);
    assert_eq!(c.practice(STUDENT), 35);
    for _ in 0..3 {
        full(&mut c, STUDENT);
    }
    assert_eq!(c.rank(data(), STUDENT), Rank::Master);
    c.apply(data(), Begin(STUDENT, Master), 0, 0).unwrap();
    assert_eq!(c.job.as_ref().unwrap().turns, 8);
}

#[test]
fn deadline_and_last_turn_pay_only_once_and_bad_actions_spend_nothing() {
    let mut c = Career::new(data().rules.starter);
    c.apply(data(), Begin(STUDENT, Compact), 0, 0).unwrap();
    let initial = c.clone();
    assert!(c.apply(data(), Work(Respond(3)), 0, 0).is_err());
    assert!(c.apply(data(), Work(Anticipate(1)), 0, 0).is_err());
    assert_eq!(initial, c);
    c.apply(data(), Work(Respond(0)), 0, 0).unwrap();
    c.apply(data(), Work(Respond(1)), data().rules.window_seconds, 0)
        .unwrap();
    assert!(c.report.as_ref().unwrap().expired);
    assert_eq!(c.xp, 15);
    assert_eq!(c.eligible(data(), COOK), Err(CareerError::Portfolio));
    c.apply(data(), Begin(STUDENT, Loan), 0, 0).unwrap();
    for m in [Respond(0), Anticipate(1), Polish, Close] {
        c.apply(data(), Work(m), 0, 0).unwrap();
    }
    assert_eq!(c.xp, 55);
    let paid = c.clone();
    assert_eq!(c.apply(data(), Work(Close), 0, 0), Err(CareerError::NoJob));
    assert!(!c.expire(data(), data().rules.window_seconds));
    assert_eq!(paid, c);
}

#[test]
fn every_personal_chain_is_playable_and_pays_once_on_final_handoff() {
    let mut titles = HashSet::new();
    for story in data().stories() {
        let brief = story.brief(data());
        assert!(titles.insert(&brief.title));
        assert!(!brief.requester.is_empty());
        let mut c = start();
        for (index, role) in brief.steps.iter().copied().enumerate() {
            assert_eq!(role.profile(data()).stage as usize, index + 1);
            if index > 0 {
                let prev = brief.steps[index - 1];
                assert!(role.profile(data()).predecessors.contains(&prev));
                while c.xp < role.threshold(data()) {
                    full(&mut c, prev);
                }
            }
            assert_eq!(c.quests.handoffs(story), &brief.steps[..index]);
            assert!(c.quests.next(data(), story).any(|r| r == role));
            let credits = c.credits;
            c.apply(data(), Begin(role, Loan), 0, 0).unwrap();
            let predicted = c.preview(data(), c.job.as_ref().unwrap(), Outcome::Full);
            assert_eq!(
                predicted.story_bonus,
                if index == 2 {
                    data().rules.story_bonus
                } else {
                    0
                }
            );
            assert_eq!(c.quests.handoffs(story), &brief.steps[..index]);
            finish(&mut c);
            assert_eq!(c.report.as_ref(), Some(&predicted));
            assert_eq!(c.credits - credits, predicted.credits);
        }
        assert_eq!(c.quests.handoffs(story), &brief.steps);
        assert!(c.quests.next(data(), story).next().is_none());
        full(&mut c, brief.steps[2]);
        assert_eq!(c.report.as_ref().unwrap().story_bonus, 0);
        assert_eq!(c.quests.handoffs(story), &brief.steps);
    }
}

#[test]
fn showcase_house_act_carries_over_across_expiry_and_partial_retries() {
    let mut c = start();
    full(&mut c, MUSICIAN);
    full(&mut c, COOK);
    full(&mut c, EVENT_PLANNER);
    full(&mut c, EVENT_PLANNER);
    full(&mut c, ACTOR);
    assert_eq!(c.quests.handoffs(Story(0)), &[MUSICIAN, EVENT_PLANNER]);
    assert_eq!(c.quests.handoffs(Story(1)), &[COOK, EVENT_PLANNER]);
    c.apply(data(), Begin(ENTERTAINER, Loan), 0, 0).unwrap();
    assert!(c.expire(data(), data().rules.window_seconds));
    assert!(!c.expire(data(), data().rules.window_seconds));
    let record = c.quests.record(ENTERTAINER).unwrap();
    assert_eq!(record.outcome, Outcome::Deferred);
    assert!(record.expired);
    c.apply(data(), Begin(ENTERTAINER, Loan), 0, 0).unwrap();
    for m in [Respond(0), Inspect, Respond(1), Inspect, Respond(2), Close] {
        c.apply(data(), Work(m), 0, 0).unwrap();
    }
    assert_eq!(
        c.quests.record(ENTERTAINER).unwrap().outcome,
        Outcome::Partial
    );
    assert_eq!(c.report.as_ref().unwrap().story_bonus, 0);
    assert_eq!(c.quests.handoffs(Story(0)), &[MUSICIAN, EVENT_PLANNER]);
    full(&mut c, ENTERTAINER);
    assert_eq!(
        c.report.as_ref().unwrap().story_bonus,
        data().rules.story_bonus
    );
    assert_eq!(
        c.quests.handoffs(Story(0)),
        &[MUSICIAN, EVENT_PLANNER, ENTERTAINER]
    );
    let settled = c.clone();
    assert_eq!(c.apply(data(), Work(Close), 0, 0), Err(CareerError::NoJob));
    assert_eq!(c, settled);
}
