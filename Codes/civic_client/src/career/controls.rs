use crate::{
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
    interaction::PendingInteraction,
    session::Session,
};
use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::Activate, window::PrimaryWindow};
use civic_game::{Career, CareerAction, GameData, Kit, Profession, Story, now_seconds};
use civic_protocol::{SessionOperation, SessionResult};

#[derive(Event)]
pub(crate) struct OpenBoard;

#[derive(Event, Component, Clone)]
pub(crate) struct OpenVisit {
    pub key: String,
    pub offers: Vec<Profession>,
    pub career: Box<Career>,
}

#[derive(Component)]
pub(super) struct CareerRoot;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    #[default]
    Market,
    Paths,
    Skills,
    Board,
    Preparation,
    Journal,
    Field,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    Close,
    Select(Profession),
    Tier(u8),
    Track(Story),
    Guide(Profession),
    Page(Page),
    Kit(Kit),
    Submit(CareerAction),
}

#[derive(Resource, Default)]
pub(super) struct Desk {
    pub career: Career,
    pub selected: Profession,
    pub guide: Option<Profession>,
    pub location: Option<String>,
    pub offers: Vec<Profession>,
    pub page: Page,
    pub kit: Kit,
    pub tracked: Option<Story>,
    pub error: Option<String>,
    pending: Option<u64>,
}

impl Desk {
    pub fn open(&self) -> bool {
        self.page != Page::Market
    }

    pub fn tracked_story(&self, data: &GameData) -> Option<Story> {
        self.tracked
            .filter(|&s| self.career.quests.next(data, s).next().is_some())
    }

    pub fn suggested(&self, data: &GameData) -> Option<Profession> {
        self.guide.or_else(|| {
            self.tracked_story(data).and_then(|story| {
                self.career
                    .quests
                    .next(data, story)
                    .find(|&r| self.career.eligible(data, r).is_ok())
            })
        })
    }

    fn close(&mut self) {
        self.location = None;
        self.offers.clear();
        self.page = Page::Market;
        self.error = None;
    }

    fn navigate(&mut self, page: Page) {
        self.error = None;
        match page {
            Page::Paths => self.selected = self.career.active,
            Page::Skills => {
                self.selected = self
                    .career
                    .job
                    .as_ref()
                    .map_or(self.career.active, |job| job.role);
            }
            _ => {}
        }
        self.page = page;
    }

    fn show_offers(&mut self, data: &GameData, offers: Vec<Profession>) {
        self.selected = self
            .suggested(data)
            .filter(|r| offers.contains(r))
            .unwrap_or(offers[0]);
        self.offers = offers;
        self.kit = Kit::Loan;
        self.navigate(Page::Board);
    }

    fn submit(&mut self, session: &mut Session, action: CareerAction) {
        self.pending = Some(session.request(SessionOperation::Career(action)));
    }
}

pub(super) fn tier_roles(data: &GameData, tier: u8) -> impl Iterator<Item = Profession> + '_ {
    Profession::ALL
        .iter()
        .copied()
        .filter(move |role| role.profile(data).stage == tier)
}

/// New placements first, followed by repeatable assignments in unlocked professions.
pub(super) fn offers<'a>(
    career: &'a Career,
    data: &'a GameData,
) -> impl Iterator<Item = Profession> + 'a {
    [true, false].into_iter().flat_map(move |placement| {
        Profession::ALL.iter().copied().filter(move |&role| {
            (career.delivered(role) == 0) == placement && career.eligible(data, role).is_ok()
        })
    })
}

pub(super) const SHORTCUTS: [(Action, Page); 3] = [
    (Action::Career, Page::Paths),
    (Action::Skills, Page::Skills),
    (Action::Journal, Page::Journal),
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
            let choices = offers(&desk.career, &data).collect();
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
    blocked: Res<GameplayInputBlocked>,
    interaction: Res<PendingInteraction>,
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
        Control::Guide(role) => {
            desk.guide = Some(role);
            desk.close();
        }
        Control::Track(story) => {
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
        Control::Page(page) => desk.navigate(page),
        Control::Kit(kit) => desk.kit = kit,
        Control::Submit(action) => desk.submit(&mut session, action),
        Control::Close => desk.close(),
    }
}

pub(super) fn keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    windows: Query<&Window, With<PrimaryWindow>>,
    interaction: Res<PendingInteraction>,
    mut desk: ResMut<Desk>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    if windows.single().is_ok_and(|w| w.focused)
        && (desk.open() || (!blocked.is_blocked() && interaction.0.is_none()))
    {
        if desk.open() && bindings.just_pressed(Action::Back, &keys) {
            if desk.page == Page::Preparation {
                desk.navigate(Page::Board);
            } else {
                desk.close();
            }
        } else if desk.pending.is_none()
            && let Some((_, page)) = SHORTCUTS
                .into_iter()
                .find(|(action, _)| bindings.just_pressed(*action, &keys))
        {
            if desk.page == page {
                desk.close();
            } else if page == Page::Skills && desk.page == Page::Board {
                desk.navigate(Page::Preparation);
            } else if page == Page::Skills && desk.page == Page::Preparation {
                desk.navigate(Page::Board);
            } else {
                desk.navigate(page);
            }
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
            SessionResult::Career(career) => {
                let started = desk.career.job.is_none() && career.job.is_some();
                let ended = desk.career.job.is_some() && career.job.is_none();
                let moved = desk
                    .career
                    .job
                    .as_ref()
                    .zip(career.job.as_ref())
                    .is_some_and(|(a, b)| a.done != b.done || (b.turns == 0 && a.turns > 0));
                desk.career = *career;
                if started || moved {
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
    mut commands: Commands,
    roots: Query<Entity, With<CareerRoot>>,
    mut desk: ResMut<Desk>,
    mut focus: ResMut<InputFocus>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    for entity in &roots {
        commands.entity(entity).despawn();
    }
    *desk = Desk::default();
    focus.clear();
    blocked.set(InputBlocker::Career, false);
}
