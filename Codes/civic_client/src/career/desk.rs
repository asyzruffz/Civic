//! Selection, navigation and the last authoritative career snapshot.
use bevy::prelude::*;
use civic_game::{Career, CareerAction, GameData, Kit, Profession, Story};

#[derive(Component)]
pub(super) struct CareerRoot;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Page {
    #[default]
    World,
    Paths,
    Skills,
    Board,
    Preparation,
    Journal,
    Bag,
    Field,
    Map,
    Community,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(super) enum Control {
    Close,
    Back,
    Shortcut(Page),
    Place(Entity),
    TrackPlace(Option<Entity>),
    Review(CareerAction),
    CancelReview,
    Select(Profession),
    Tier(u8),
    Track(Story),
    Guide(Profession),
    Page(Page),
    Kit(Kit),
    Submit(CareerAction),
    Inventory(super::bag::Choice),
}

#[derive(Resource)]
pub(super) struct Desk {
    pub career: Career,
    pub bag: super::bag::Selection,
    pub storage: Option<String>,
    pub review: Option<CareerAction>,
    pub place: Option<Entity>,
    pub destination: Option<Entity>,
    pub checked_at: Option<Vec3>,
    pub selected: Profession,
    pub guide: Option<Profession>,
    pub location: Option<String>,
    pub offers: Vec<Profession>,
    pub page: Page,
    trail: Vec<(Page, Profession)>,
    pub kit: Kit,
    pub tracked: Option<Story>,
    pub error: Option<String>,
    pub(super) pending: Option<u64>,
}

impl Desk {
    pub(super) fn new(data: &GameData) -> Self {
        let selected = data.rules.starter;
        Self {
            selected,
            career: Career::new(selected),
            bag: default(),
            storage: None,
            review: None,
            place: None,
            destination: None,
            checked_at: None,
            guide: None,
            location: None,
            offers: Vec::new(),
            page: Page::default(),
            trail: Vec::new(),
            kit: Kit::default(),
            tracked: None,
            error: None,
            pending: None,
        }
    }

    pub fn open(&self) -> bool {
        self.page != Page::World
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

    pub(super) fn close(&mut self) {
        self.trail.clear();
        self.location = None;
        self.place = None;
        self.offers.clear();
        self.bag = default();
        self.storage = None;
        self.review = None;
        self.checked_at = None;
        self.page = Page::World;
        self.error = None;
    }

    pub(super) fn back_label(&self) -> Option<&'static str> {
        self.trail.last().map(|(page, _)| match page {
            Page::Board => "Back to offer",
            Page::Journal => "Back to journal",
            Page::Paths => "Back to career",
            Page::Skills => "Back to skills",
            _ => "Back",
        })
    }

    pub(super) fn follow(&mut self, page: Page) {
        if self.open() && self.storage.is_none() {
            self.trail.push((self.page, self.selected));
        }
        self.show(page);
    }

    pub(super) fn back(&mut self) {
        if self.review.take().is_some() || (self.page == Page::Bag && self.bag.dismiss()) {
            self.error = None;
        } else if let Some((page, role)) = self.trail.pop() {
            self.show(page);
            self.selected = role;
        } else {
            self.close();
        }
    }

    pub(super) fn shortcut(&mut self, page: Page) {
        match (self.page, page) {
            (here, next) if here == next => self.close(),
            (Page::Board, Page::Skills) => self.follow(Page::Preparation),
            (Page::Preparation, Page::Skills) => self.back(),
            _ => self.navigate(page),
        }
    }

    pub(super) fn navigate(&mut self, page: Page) {
        self.trail.clear();
        self.show(page);
    }

    fn show(&mut self, page: Page) {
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
        self.bag = default();
        self.storage = None;
        self.review = None;
        self.checked_at = None;
        self.page = page;
    }

    pub(super) fn show_offers(&mut self, data: &GameData, offers: Vec<Profession>) {
        let Some(&first) = offers.first() else { return };
        self.selected = self
            .suggested(data)
            .filter(|r| offers.contains(r))
            .unwrap_or(first);
        self.offers = offers;
        self.kit = Kit::Loan;
        self.navigate(Page::Board);
    }
}

pub(super) fn tier_roles(data: &GameData, tier: u8) -> impl Iterator<Item = Profession> + '_ {
    data.professions()
        .filter(move |role| role.profile(data).stage == tier)
}
