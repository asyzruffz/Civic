//! Resolve interactions against the same character position, content and clock as work.
use bevy::prelude::*;
use civic_game::{
    Career, CareerAction, Character, GameData, Interactable, Interaction, Move, Position,
    nearest_interaction, now_seconds,
};
use civic_protocol::SessionResult;

fn nearby<'a>(
    position: &Position,
    targets: &'a Query<(&Position, &Interactable)>,
) -> Option<&'a Interaction> {
    nearest_interaction(
        position.0,
        targets.iter().map(|(pos, target)| (pos.0, target)),
    )
}

pub(crate) fn execute(
    In(action): In<CareerAction>,
    data: Res<GameData>,
    mut players: Query<(&Position, &mut Career), With<Character>>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok((pos, mut career)) = players.single_mut() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    let required = match action {
        CareerAction::Begin(role, _) => {
            let Some(profile) = data.profile(role) else {
                return SessionResult::Rejected("Unknown profession.".into());
            };
            Some(profile.contact.as_str())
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
        && !matches!(nearby(pos, &targets), Some(Interaction::Quest(here)) if here == key)
    {
        return SessionResult::Rejected(format!("Go to {} first.", data.name(key).unwrap_or(key)));
    }
    match career.apply(&data, action, now_seconds(), fastrand::u8(..)) {
        Ok(()) => SessionResult::Career(Box::new(career.clone())),
        Err(reason) => SessionResult::Rejected(reason.reason().into()),
    }
}

pub(crate) fn interact(
    data: Res<GameData>,
    players: Query<(&Position, &Career), With<Character>>,
    targets: Query<(&Position, &Interactable)>,
) -> SessionResult {
    let Ok((pos, career)) = players.single() else {
        return SessionResult::Rejected("Character unavailable.".into());
    };
    match nearby(pos, &targets) {
        Some(Interaction::CareerBoard) => SessionResult::CareerBoard,
        Some(Interaction::Quest(key)) => visit(&data, career, key),
        Some(Interaction::Dialogue { speaker, messages }) => SessionResult::Dialogue {
            speaker: speaker.clone(),
            messages: messages.clone(),
        },
        None => SessionResult::Rejected("No interaction is in range.".into()),
    }
}

fn visit(data: &GameData, career: &Career, key: &str) -> SessionResult {
    let contact = data.contact(key);
    let mut offers = Vec::new();
    let greeting = if let Some(job) = &career.job {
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
