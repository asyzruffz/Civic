use super::desk::{CareerRoot, Control, Desk, Page, tier_roles};
use crate::{
    input::{Action, BoundKeys, GameplayInputBlocked, InputBlocker},
    interaction::PendingInteraction,
    session::Session,
};
use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::Activate, window::PrimaryWindow};
use civic_game::{Career, CareerAction, GameData, Kit, Profession, now_seconds};
use civic_protocol::{SessionOperation, SessionResult};

#[derive(Event)]
pub(crate) struct OpenBoard;

#[derive(Event, Component, Clone)]
pub(crate) struct OpenVisit {
    pub key: String,
    pub offers: Vec<Profession>,
    pub career: Box<Career>,
}

impl Desk {
    pub(super) fn submit(&mut self, session: &mut Session, action: CareerAction) {
        self.error = None;
        self.pending = Some(session.request(SessionOperation::Career(action)));
    }
}

pub(super) const SHORTCUTS: [(Action, Page); 5] = [
    (Action::Career, Page::Paths),
    (Action::Skills, Page::Skills),
    (Action::Journal, Page::Journal),
    (Action::Bag, Page::Bag),
    (Action::Map, Page::Map),
];

pub(super) fn open_board(
    _: On<OpenBoard>,
    data: Res<GameData>,
    mut desk: ResMut<Desk>,
    blocked: Res<GameplayInputBlocked>,
) {
    if !blocked.is_blocked() && !desk.open() {
        desk.location = None;
        if desk.career.job.is_some() {
            desk.navigate(Page::Journal);
        } else {
            let choices = desk.career.offers(&data).collect();
            desk.show_offers(&data, choices);
        }
    }
}

pub(super) fn open_visit(visit: On<OpenVisit>, mut desk: ResMut<Desk>, data: Res<GameData>) {
    desk.career = *visit.career.clone();
    desk.location = Some(visit.key.clone());
    if desk.career.job.is_some() {
        desk.navigate(Page::Field);
    } else if !visit.offers.is_empty() {
        desk.show_offers(&data, visit.offers.clone());
    }
}

pub(super) fn activate(
    event: On<Activate>,
    data: Res<GameData>,
    controls: Query<&Control>,
    mut desk: ResMut<Desk>,
    mut session: ResMut<Session>,
    (blocked, interaction): (Res<GameplayInputBlocked>, Res<PendingInteraction>),
    keys: Res<ButtonInput<KeyCode>>,
) {
    let Ok(&control) = controls.get(event.entity) else {
        return;
    };
    if !desk.open() && (blocked.is_blocked() || interaction.0.is_some()) {
        return;
    }
    if desk.pending.is_some() && control != Control::Close {
        return;
    }
    desk.error = None;
    match control {
        Control::Shortcut(page) => desk.shortcut(page),
        Control::Place(place) => desk.place = Some(place),
        Control::TrackPlace(place) => {
            desk.destination = place;
            desk.guide = None;
            desk.close();
        }
        Control::Review(action) => desk.review = Some(action),
        Control::CancelReview => desk.review = None,
        Control::Guide(role) => {
            desk.destination = None;
            desk.guide = Some(role);
            desk.close();
        }
        Control::Track(story) => {
            desk.destination = None;
            desk.guide = None;
            desk.tracked = (desk.tracked != Some(story)).then_some(story);
        }
        Control::Tier(tier) => {
            let active = desk.career.active;
            if let Some(role) =
                tier_roles(&data, tier).min_by_key(|&r| (r != active, !desk.career.unlocked(r)))
            {
                desk.selected = role;
            }
        }
        Control::Select(role) => {
            desk.selected = role;
            desk.kit = Kit::Loan;
        }
        Control::Page(page) => desk.follow(page),
        Control::Back => desk.back(),
        Control::Kit(kit) => desk.kit = kit,
        Control::Inventory(choice) => {
            let choice = if let super::bag::Choice::Item(id) = choice
                && keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
            {
                super::drag::quick(&desk, &data, id).unwrap_or(choice)
            } else {
                choice
            };
            super::bag::select(&mut desk, &mut session, &data, choice);
        }
        Control::Submit(action) => {
            desk.review = None;
            desk.submit(&mut session, action);
        }
        Control::Close => {
            if desk.career.job.is_some() {
                desk.guide = None;
                desk.destination = None;
            }
            desk.close()
        }
    }
}

pub(super) fn keyboard(
    keys: BoundKeys,
    windows: Query<&Window, With<PrimaryWindow>>,
    interaction: Res<PendingInteraction>,
    mut desk: ResMut<Desk>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    if windows.single().is_ok_and(|w| w.focused)
        && (desk.open() || (!blocked.is_blocked() && interaction.0.is_none()))
    {
        if desk.open() && keys.just_pressed(Action::Back) {
            desk.back();
        } else if desk.pending.is_none()
            && let Some((_, page)) = SHORTCUTS
                .into_iter()
                .find(|(action, _)| keys.just_pressed(*action))
        {
            desk.shortcut(page);
        }
    }
    if blocked.contains(InputBlocker::Career) != desk.open() {
        blocked.set(InputBlocker::Career, desk.open());
    }
}

pub(super) fn receive(mut desk: ResMut<Desk>, mut session: ResMut<Session>) {
    if let Some(id) = desk.pending {
        let Some(reply) = session.take_reply(id) else {
            return;
        };
        desk.pending = None;
        match reply.result {
            SessionResult::Storage { key, career } if !desk.open() => {
                desk.career = *career;
                desk.navigate(Page::Bag);
                desk.storage = Some(key);
                desk.checked_at = session.position();
            }
            SessionResult::Career(career) => {
                let started = desk.career.job.is_none() && career.job.is_some();
                let ended = desk.career.job.is_some() && career.job.is_none();
                let moved = desk
                    .career
                    .job
                    .as_ref()
                    .zip(career.job.as_ref())
                    .is_some_and(|(a, b)| a.done != b.done || (b.turns == 0 && a.turns > 0));
                if desk
                    .bag
                    .moving
                    .is_some_and(|moving| moving.revision != career.inventory.revision())
                    || desk
                        .bag
                        .preview
                        .is_some_and(|(_, revision)| revision != career.inventory.revision())
                {
                    desk.bag.moving = None;
                    desk.bag.preview = None;
                    desk.error = Some(civic_game::BagError::Stale.message());
                }
                desk.career = *career;
                if ended {
                    desk.review = None;
                }
                if started || moved {
                    desk.destination = None;
                    desk.guide = None;
                    desk.close();
                } else if ended && desk.page == Page::Field {
                    desk.navigate(Page::Journal);
                } else if ended && desk.page == Page::Skills {
                    desk.navigate(Page::Skills);
                }
            }
            SessionResult::Rejected(message) => desk.error = Some(message),
            _ => {}
        }
    }
    if desk.storage.is_some() && session.position() != desk.checked_at {
        desk.close();
    }
    if desk
        .career
        .job
        .as_ref()
        .is_some_and(|j| now_seconds() >= j.deadline)
    {
        desk.submit(&mut session, CareerAction::View);
    }
}

pub(super) fn cleanup(
    data: Res<GameData>,
    mut commands: Commands,
    roots: Query<Entity, With<CareerRoot>>,
    mut desk: ResMut<Desk>,
    mut focus: ResMut<InputFocus>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    *desk = Desk::new(&data);
    focus.clear();
    blocked.set(InputBlocker::Career, false);
}
