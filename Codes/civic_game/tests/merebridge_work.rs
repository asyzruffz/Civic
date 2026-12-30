use civic_game::{
    AssetRoot, Career,
    CareerAction::*,
    CareerError, GameData, Kit, Move, Outcome, Profession,
    Stroke::{self, *},
    Task,
};
use std::sync::OnceLock;

fn data() -> &'static GameData {
    static DATA: OnceLock<GameData> = OnceLock::new();
    DATA.get_or_init(|| {
        GameData::load(&AssetRoot::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../Assets"
        )))
        .unwrap()
    })
}

fn stroke(c: &mut Career, input: Stroke) {
    let step = c.job.as_ref().unwrap().done;
    c.apply(data(), Operate { step, input }, 0, 0).unwrap();
}

fn perform(c: &mut Career) {
    let job = c.job.as_ref().unwrap();
    let site = job.station(data()).unwrap();
    let state = &job.field;
    assert_eq!(
        site.needs,
        c.cargo()
            .and_then(|i| i.kind.definition(data()))
            .map_or("", |d| d.key.as_str())
    );
    let goal = state.goal(site.task);
    match site.task {
        Task::Response => panic!("{} uses a menu", site.name),
        Task::Take | Task::Meet | Task::Hand => stroke(c, Use),
        Task::Fit | Task::Pair => {
            for _ in 0..goal {
                stroke(c, Right);
            }
            stroke(c, Up);
        }
        Task::Play => {
            for note in state.phrase() {
                stroke(c, note);
            }
        }
        Task::Balance => {
            for _ in 0..goal {
                stroke(c, Right);
            }
        }
        Task::Route => {
            let path = match (state.barrier(), goal) {
                (3, 8) => [Right, Right, Down, Down],
                (1, 8) => [Down, Down, Right, Right],
                (1, 2) => [Down, Right, Right, Up],
                _ => unreachable!(),
            };
            for input in path {
                stroke(c, input);
            }
        }
    }
}

fn finish(c: &mut Career) {
    for _ in 0..c.job.as_ref().unwrap().required {
        if c.job.as_ref().is_none_or(|j| j.outcome() == Outcome::Full) {
            return;
        }
        perform(c);
    }
}

#[test]
fn every_profession_can_deliver_varied_personal_work_without_a_quest() {
    assert_eq!(data().professions().len(), 24);
    for role in data().professions() {
        let mut c = Career::new(role);
        for draw in 0..16 {
            c.apply(data(), Practice, 0, draw).unwrap();
            assert_eq!(
                c.apply(data(), Work(Move::Respond(0)), 0, 0),
                Err(CareerError::WrongTool)
            );
            assert_eq!(
                c.apply(data(), Work(Move::Close), 0, 0),
                Err(CareerError::WrongTool)
            );
            assert_eq!(
                c.apply(
                    data(),
                    Operate {
                        step: 1,
                        input: Use
                    },
                    0,
                    0
                ),
                Err(CareerError::WrongTool)
            );
            finish(&mut c);
            assert!(c.job.is_none(), "{role:?} {draw}");
            let report = c.report.as_ref().unwrap();
            assert!(report.routine && report.quality);
            assert_eq!(c.xp, 10 * (u32::from(draw) + 1));
            assert_eq!(c.practice(role), 4 * (u32::from(draw) + 1));
            assert_eq!(c.delivered(role), 0);
            assert_eq!(c.credits, 0);
        }
    }
}

#[test]
fn every_profession_can_finish_with_personal_tools_and_a_confirmed_supply() {
    use civic_game::{BagAction, Kind, Location, Owner};
    let change = |c: &mut Career, action| {
        c.apply(
            data(),
            Bag {
                revision: c.inventory.revision(),
                action,
            },
            0,
            0,
        )
        .unwrap();
    };
    for role in data().professions() {
        let mut c = Career::new(role);
        change(&mut c, BagAction::Claim);
        let tools: Vec<_> = c
            .inventory
            .items()
            .filter(|item| matches!(item.kind, Kind::Primary(_) | Kind::Utility(_)))
            .map(|item| item.id)
            .collect();
        for id in tools {
            change(&mut c, BagAction::Equip(id));
        }
        let source = c.inventory.slot(Location::Locker).unwrap().id;
        change(&mut c, BagAction::Withdraw(source, 1));
        let supply = c.inventory.slot(Location::Bag).unwrap().id;
        c.apply(data(), Practice, 0, 0).unwrap();
        assert_eq!(c.job.as_ref().unwrap().field.extra, 0);
        assert_eq!(
            c.job.as_ref().unwrap().field.tool,
            role.profile(data()).effect
        );
        while !c
            .job
            .as_ref()
            .unwrap()
            .station(data())
            .unwrap()
            .task
            .manual()
        {
            perform(&mut c);
        }
        change(&mut c, BagAction::Offer(supply));
        perform(&mut c);
        assert!(c.inventory.get(supply).is_none());
        if c.job.is_some() {
            finish(&mut c);
        }
        let report = c.report.unwrap();
        assert_eq!(report.personal_used, 1, "{role:?}");
        assert!(!report.returned_tool);
        for slot in [Location::Primary, Location::Utility] {
            assert_eq!(c.inventory.slot(slot).unwrap().owner, Owner::Personal);
        }
        assert_eq!(
            c.inventory
                .items()
                .filter(|i| i.location == Location::Locker)
                .map(|i| i.quantity)
                .sum::<u8>(),
            civic_game::Inventory::STARTER_SUPPLIES - 1
        );
        assert_eq!(c.inventory.space(data(), Location::Bag).free(), 12);
    }
}

#[test]
fn mistakes_keep_custody_and_retries_do_not_multiply_preparation_credit() {
    let role = data().rules.starter;
    let mut c = Career::new(role);
    for _ in 0..2 {
        c.apply(data(), Practice, 0, 0).unwrap();
        perform(&mut c);
        assert_eq!(
            c.apply(
                data(),
                Operate {
                    step: 1,
                    input: Use
                },
                0,
                0
            ),
            Err(CareerError::WrongTool)
        );
        stroke(&mut c, Left);
        assert_eq!(
            c.cargo().unwrap().kind.definition(data()).unwrap().key,
            "satchel"
        );
        perform(&mut c);
        assert_eq!(c.practice(role), 1);
        assert_eq!(c.xp, 0);
        c.apply(data(), Release, 0, 0).unwrap();
    }
    c.apply(data(), Practice, 0, 9).unwrap();
    perform(&mut c);
    assert!(c.expire(data(), data().rules.window_seconds));
    assert!(c.job.is_none());
    assert_eq!(c.practice(role), 1);
}

#[test]
fn formal_awards_top_up_and_only_one_courier_can_consume_a_kitchen_order() {
    let (cook, courier) = (Profession(2), Profession(6));
    let mut c = Career::new(data().rules.starter);
    for role in [data().rules.starter, courier, cook] {
        c.apply(data(), Begin(role, Kit::Loan), 0, 0).unwrap();
        let before = c.xp;
        finish(&mut c);
        assert_eq!(c.xp, before + 10);
        c.apply(data(), Work(Move::Close), 0, 0).unwrap();
        let report = c.report.as_ref().unwrap();
        assert_eq!(c.xp, before + report.xp);
        assert_eq!(c.practice(role), report.practice);
    }
    assert_eq!(c.waiting(courier), 1);
    assert!(c.apply(data(), Collect, 0, 0).is_err());
    c.apply(data(), Switch(courier), 0, 0).unwrap();
    c.apply(data(), Collect, 0, 0).unwrap();
    assert_eq!(
        c.cargo().unwrap().kind.definition(data()).unwrap().key,
        "meal"
    );
    assert!(c.apply(data(), Switch(cook), 0, 0).is_err());
    c.apply(data(), Release, 0, 0).unwrap();
    c.apply(data(), Collect, 0, 1).unwrap();
    finish(&mut c);
    assert_eq!(c.waiting(courier), 0);
    assert_eq!(c.apply(data(), Collect, 0, 0), Err(CareerError::WrongTool));
}

#[test]
fn ledger_preview_keeps_the_duplicate_until_both_lines_balance() {
    let mut c = Career::new(Profession(15));
    c.apply(data(), Practice, 0, 6).unwrap();
    perform(&mut c);
    let state = &c.job.as_ref().unwrap().field;
    let goal = state.goal(Task::Pair);
    assert!(state.ledger()[0] > 0);
    assert_eq!(state.ledger().iter().sum::<i16>(), 0);
    stroke(&mut c, Up);
    assert_eq!(c.job.as_ref().unwrap().done, 1);
    for _ in 0..goal {
        stroke(&mut c, Right);
    }
    assert_eq!(c.job.as_ref().unwrap().field.ledger(), [0; 4]);
    assert_eq!(c.practice(Profession(15)), 0);
    stroke(&mut c, Up);
    assert_eq!(c.practice(Profession(15)), 1);
}

#[test]
fn two_lunches_stay_identifiable_across_cook_courier_release_and_expiry() {
    use civic_game::{BagAction, Location};
    let (cook, courier) = (Profession(2), Profession(6));
    let mut c = Career::new(data().rules.starter);
    let mut ids = Vec::new();
    for role in [data().rules.starter, courier, cook, cook] {
        c.apply(data(), Begin(role, Kit::Loan), 0, 0).unwrap();
        finish(&mut c);
        c.apply(data(), Work(Move::Close), 0, 0).unwrap();
        if role == cook {
            ids.push(c.report.as_ref().unwrap().accepted.unwrap());
        }
    }
    assert_ne!(ids[0], ids[1]);
    c.apply(data(), Switch(courier), 0, 0).unwrap();
    for retry in 0..2 {
        c.apply(data(), Collect, 0, 0).unwrap();
        assert_eq!(c.waiting(courier), 1);
        assert_eq!(c.cargo().unwrap().id, ids[0]);
        let action = Bag {
            revision: c.inventory.revision(),
            action: BagAction::Load(1),
        };
        c.apply(data(), action, 0, 0).unwrap();
        assert_eq!(c.waiting(courier), 0);
        assert_eq!(c.inventory.space(data(), Location::Bag).used, 2);
        assert!(c.apply(data(), action, 0, 0).is_err());
        if retry == 0 {
            c.apply(data(), Release, 0, 0).unwrap();
            continue;
        }
        let xp = c.xp;
        perform(&mut c);
        assert_eq!(c.xp, xp + 10);
        assert_eq!(c.report.as_ref().unwrap().accepted, Some(ids[0]));
        assert_eq!(c.cargo().unwrap().id, ids[1]);
        assert!(c.expire(data(), data().rules.window_seconds));
        assert!(c.inventory.get(ids[0]).is_none());
        assert_eq!(
            c.inventory.get(ids[1]).unwrap().location,
            Location::Rack(courier)
        );
        assert_eq!(c.waiting(courier), 1);
        assert_eq!(c.xp, xp + 10);
    }
}

fn equipped(role: Profession, seed: u8) -> Career {
    let mut c = Career::new(role);
    c.apply(
        data(),
        Bag {
            revision: 0,
            action: civic_game::BagAction::Claim,
        },
        0,
        0,
    )
    .unwrap();
    let id = c
        .inventory
        .items()
        .find(|i| i.kind == civic_game::Kind::Utility(role))
        .unwrap()
        .id;
    c.apply(
        data(),
        Bag {
            revision: c.inventory.revision(),
            action: civic_game::BagAction::Equip(id),
        },
        0,
        0,
    )
    .unwrap();
    c.apply(data(), Practice, 0, seed).unwrap();
    c
}

fn finish_step(c: &mut Career) {
    let job = c.job.as_ref().unwrap();
    let task = job.station(data()).unwrap().task;
    let f = &job.field;
    let current = f.cursor;
    let target = f.goal(task);
    let mut motions = Vec::new();
    match task {
        Task::Route => {
            for pair in f.trail().windows(2) {
                motions.push(match i16::from(pair[1]) - i16::from(pair[0]) {
                    1 => Right,
                    -1 => Left,
                    3 => Down,
                    -3 => Up,
                    _ => unreachable!(),
                });
            }
        }
        Task::Fit | Task::Pair => {
            motions.extend(std::iter::repeat_n(
                Right,
                usize::from((target + 4 - current) % 4),
            ));
            motions.push(Up);
        }
        Task::Play => motions.extend_from_slice(&f.phrase()[current as usize..]),
        Task::Balance => motions.resize(usize::from(target - current), Right),
        _ => motions.push(Use),
    }
    for input in motions {
        stroke(c, input);
    }
}

#[test]
fn every_utility_changes_its_own_station_and_keeps_the_route_playable() {
    use civic_game::Utility as Tool;
    let mut tools = std::collections::HashSet::new();
    for role in data().professions() {
        let effect = role.profile(data()).effect.unwrap();
        assert!(tools.insert(effect));
        for seed in 0..8 {
            let mut c = equipped(role, seed);
            let mut applied = false;
            while let Some(j) = c.job.as_ref() {
                let step = j.done;
                let task = j.station(data()).unwrap().task;
                if j.field.utility_at(step, task).is_some() {
                    let before = c.clone();
                    stroke(&mut c, Utility);
                    assert_ne!(before, c, "{effect:?}");
                    applied = true;
                    if effect == Tool::Adapter {
                        assert_eq!(c.cargo().unwrap().source, "work.bulletin-press");
                    }
                    if c.job.as_ref().is_some_and(|j| j.done == step) {
                        let field = &c.job.as_ref().unwrap().field;
                        assert!(field.assist.active);
                        match effect {
                            Tool::Scoop => assert_eq!(field.cursor, 2),
                            Tool::Duplicate | Tool::Angle | Tool::Scanner => {
                                assert_eq!(field.cursor, field.goal(task))
                            }
                            Tool::Gauge => {
                                stroke(&mut c, Left);
                                assert_eq!(c.job.as_ref().unwrap().field.errors, 0);
                            }
                            Tool::Sightline => {
                                stroke(&mut c, Up);
                                assert_eq!(c.job.as_ref().unwrap().field.errors, 0);
                            }
                            Tool::Clips | Tool::Proposal => {
                                let direction = if task == Task::Route && field.barrier() == 1 {
                                    Down
                                } else {
                                    Right
                                };
                                stroke(&mut c, direction);
                                stroke(&mut c, Utility);
                                assert_eq!(c.job.as_ref().unwrap().field.cursor, 0);
                            }
                            _ => {}
                        }
                    }
                }
                if c.job.as_ref().is_some_and(|j| j.done == step) {
                    finish_step(&mut c);
                }
                assert!(
                    c.job.as_ref().is_none_or(|j| j.done > step),
                    "{role:?} {step}"
                );
            }
            assert!(applied);
            let report = c.report.unwrap();
            assert_eq!(report.xp, 10);
            assert!(report.quality);
            if effect == Tool::Release {
                assert_eq!(report.site_used, 2);
            }
        }
    }
    assert_eq!(tools.len(), 24);
}

#[test]
fn cue_clip_restores_the_marked_entrance_and_a_loan_cannot_invoke_it() {
    let role = Profession(7);
    let mut loan = Career::new(role);
    loan.apply(data(), Practice, 0, 0).unwrap();
    perform(&mut loan);
    let before = loan.clone();
    assert_eq!(
        loan.apply(
            data(),
            Operate {
                step: 1,
                input: Utility
            },
            0,
            0
        ),
        Err(CareerError::WrongTool)
    );
    assert_eq!(before, loan);
    let mut c = equipped(role, 0);
    perform(&mut c);
    let notes = c.job.as_ref().unwrap().field.phrase();
    stroke(&mut c, notes[0]);
    stroke(&mut c, Utility);
    stroke(&mut c, notes[1]);
    stroke(&mut c, if notes[2] == Left { Right } else { Left });
    assert_eq!(c.job.as_ref().unwrap().field.cursor, 1);
}
