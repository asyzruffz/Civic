//! Resolve interactions against the same character position, content and clock as work.
use bevy::prelude::*;
use civic_game::{
    Access, AreaObstacle, Career, CareerAction, Character, Facing, GameData, Interactable,
    Interaction, InteractionPoint, Move, Position, SceneDialogue, nearest_interaction, now_seconds,
};
use civic_protocol::SessionResult;

fn reachable(
    pos: &Position,
    at: &Position,
    target: &Interactable,
    obstacles: &Query<&AreaObstacle>,
) -> bool {
    at.0.distance(pos.0) <= target.range
        && !obstacles.iter().any(|wall| wall.separates(pos.0, at.0))
}

fn nearby<'a>(
    position: &Position,
    targets: &'a Query<(&Position, &Interactable)>,
    obstacles: &Query<&AreaObstacle>,
) -> Option<&'a Interaction> {
    nearest_interaction(
        position.0,
        targets
            .iter()
            .filter(|(at, target)| reachable(position, at, target, obstacles))
            .map(|(pos, target)| (pos.0, target)),
    )
}

pub(crate) fn nearby_stations(
    data: Res<GameData>,
    players: Query<&Position, With<Character>>,
    obstacles: Query<&AreaObstacle>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok(pos) = players.single() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    SessionResult::NearbyStations(
        targets
            .iter()
            .filter_map(|(at, target)| {
                let Interaction::Quest(key) = &target.interaction else {
                    return None;
                };
                (data.site(key).is_some() && reachable(pos, at, target, &obstacles))
                    .then(|| key.clone())
            })
            .collect(),
    )
}

pub(crate) fn execute(
    In(action): In<CareerAction>,
    data: Res<GameData>,
    mut players: Query<(&Position, &mut Career, &mut Facing), With<Character>>,
    obstacles: Query<&AreaObstacle>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok((pos, mut career, mut facing)) = players.single_mut() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    let required = match action {
        CareerAction::Bag { action, .. } => {
            let access = match action.access(&career, &data) {
                Ok(access) => access,
                Err(e) => return SessionResult::Rejected(e.message()),
            };
            if !matches!(access, Access::Anywhere)
                && !targets.iter().any(|(at, target)| {
                    let Interaction::Quest(key) = &target.interaction else {
                        return false;
                    };
                    let allowed = match access {
                        Access::Locker => data.home_station(key),
                        Access::Site(site) => site == key,
                        Access::Anywhere => true,
                    };
                    allowed && reachable(pos, at, target, &obstacles)
                })
            {
                return SessionResult::Rejected(match access {
                    Access::Site(key) => format!(
                        "Visit {} for this transfer.",
                        data.name(key).unwrap_or("the station")
                    ),
                    _ => "Visit a staffed home station to use storage.".into(),
                });
            }
            None
        }
        CareerAction::Begin(role, _)
        | CareerAction::Switch(role)
        | CareerAction::Train(civic_game::Skill { source: role, .. }) => {
            let Some(profile) = data.profile(role) else {
                return SessionResult::Rejected("Unknown profession.".into());
            };
            Some(profile.contact.as_str())
        }
        CareerAction::Practice | CareerAction::Collect | CareerAction::Operate { .. } => {
            let target = if action == CareerAction::Practice {
                data.site(&career.active.profile(&data).route[0])
            } else if action == CareerAction::Collect {
                career.pickup(&data).and_then(|key| data.site(key))
            } else {
                career.job.as_ref().and_then(|job| {
                    if matches!(
                        action,
                        CareerAction::Operate {
                            input: civic_game::Stroke::Utility,
                            ..
                        }
                    ) && job.field.tool == Some(civic_game::Utility::Adapter)
                    {
                        data.site(&job.role.profile(&data).backup)
                    } else {
                        job.station(&data)
                    }
                })
            };
            let Some(site) = target else {
                return SessionResult::Rejected("No active work here.".into());
            };
            let Some((at, _)) = targets.iter().find(|(at, target)| {
                matches!(&target.interaction, Interaction::Quest(key) if key == &site.key)
                    && reachable(pos, at, target, &obstacles)
            }) else {
                return SessionResult::Rejected(format!(
                    "Approach {} on the same side of the wall.",
                    site.name
                ));
            };
            if let Some(direction) = (at.0 - pos.0).with_y(0.).try_normalize() {
                facing.0 = direction;
            }
            None
        }
        CareerAction::Work(choice) => career.job.as_ref().map(|job| {
            if choice == Move::Close {
                job.role.profile(&data).contact.as_str()
            } else {
                job.destination(&data)
            }
        }),
        _ => None,
    };
    if let Some(key) = required
        && !matches!(nearby(pos, &targets, &obstacles), Some(Interaction::Quest(here)) if here == key)
    {
        return SessionResult::Rejected(format!("Go to {} first.", data.name(key).unwrap_or(key)));
    }
    match career.apply(&data, action, now_seconds(), fastrand::u8(..)) {
        Ok(()) => SessionResult::Career(Box::new(career.clone())),
        Err(reason) => SessionResult::Rejected(reason.reason()),
    }
}

pub(crate) fn interact(
    data: Res<GameData>,
    players: Query<(&Position, &Career), With<Character>>,
    obstacles: Query<&AreaObstacle>,
    residents: Query<(&InteractionPoint, &SceneDialogue)>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok((pos, career)) = players.single() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    match nearby(pos, &targets, &obstacles) {
        Some(Interaction::CareerBoard) => SessionResult::CareerBoard,
        Some(Interaction::Quest(key)) => {
            let mut result = visit(&data, career, key);
            if let SessionResult::Dialogue { messages, .. } = &mut result
                && let Some((_, resident)) =
                    residents.iter().find(|(point, _)| point.dialogue == *key)
            {
                messages.splice(..0, resident.messages.iter().cloned());
            }
            result
        }
        Some(Interaction::Dialogue { speaker, messages }) => SessionResult::Dialogue {
            speaker: speaker.clone(),
            messages: messages.clone(),
        },
        None => SessionResult::Rejected("No interaction is in range.".into()),
    }
}

fn visit(data: &GameData, career: &Career, key: &str) -> SessionResult {
    if let Some(site) = data.site(key)
        && data.contact(key).is_none()
        && site.task != civic_game::Task::Response
    {
        let role = data
            .professions()
            .find(|role| role.profile(data).route.iter().any(|s| s == key));
        for courier in data.professions() {
            let profile = courier.profile(data);
            if let Some((source, route)) = &profile.dispatch
                && route.iter().any(|s| s == key)
            {
                return SessionResult::Dialogue {
                    speaker: Some(site.name.clone()),
                    messages: vec![
                        format!(
                            "{} orders waiting for a {}. A {} can stock the rack by completing an assignment.",
                            career.waiting(courier),
                            profile.name,
                            source.profile(data).name
                        ),
                        site.instruction.clone(),
                    ],
                };
            }
        }
        let mut messages = vec![site.instruction.clone()];
        if let Some(role) = role {
            let profile = role.profile(data);
            messages.push(format!(
                "{} • {}. Practice starts at {}. Ask {} for a formal job.",
                profile.name,
                profile.kit,
                data.name(&profile.route[0]).unwrap(),
                data.name(&profile.contact).unwrap()
            ));
        }
        return SessionResult::Dialogue {
            speaker: Some(site.name.clone()),
            messages,
        };
    }
    let contact = data.contact(key);
    let mut offers = Vec::new();
    let greeting = if let Some(job) = &career.job {
        if job.field.routine {
            return SessionResult::Dialogue {
                speaker: contact.map(|npc| npc.name.clone()),
                messages: vec![format!(
                    "Continue at {}. Your journal lets you return the loan.",
                    data.name(job.destination(data)).unwrap()
                )],
            };
        }
        if job.role.profile(data).contact == key {
            contact.map(|npc| npc.hand_in.clone())
        } else if job.destination(data) == key {
            None
        } else {
            return SessionResult::Dialogue {
                speaker: contact.map(|npc| npc.name.clone()),
                messages: vec![format!(
                    "Your next stop is {}.",
                    data.name(job.destination(data)).unwrap()
                )],
            };
        }
    } else if let Some(npc) = contact {
        offers.extend(
            career
                .offers(data)
                .filter(|role| role.profile(data).contact == key),
        );
        let message = if career.delivered(data.rules.starter) == 0 {
            &npc.greeting
        } else {
            &npc.returning
        };
        if offers.is_empty() {
            return SessionResult::Dialogue {
                speaker: Some(npc.name.clone()),
                messages: vec![message.clone()],
            };
        }
        Some(message.clone())
    } else {
        return SessionResult::Dialogue {
            speaker: data.name(key).map(str::to_owned),
            messages: vec!["Talk to a resident for an assignment here.".into()],
        };
    };
    SessionResult::Visit {
        key: key.into(),
        greeting,
        offers,
        career: Box::new(career.clone()),
    }
}

pub(super) fn expire(data: Res<GameData>, mut players: Query<&mut Career, With<Character>>) {
    let now = now_seconds();
    for mut player in &mut players {
        if player.job.as_ref().is_some_and(|job| now >= job.deadline) {
            player.expire(&data, now);
        }
    }
}
