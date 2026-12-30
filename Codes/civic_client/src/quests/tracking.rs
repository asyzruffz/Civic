use bevy::prelude::*;
use civic_game::{Career, GameData, Profession, Story};

#[derive(Resource, Default)]
pub(crate) struct Tracking {
    tracked: Option<Story>,
    guide: Option<Profession>,
    destination: Option<Entity>,
}

impl Tracking {
    pub fn toggle(&mut self, story: Story) {
        self.clear_waypoint();
        self.tracked = (self.tracked != Some(story)).then_some(story);
    }

    pub fn guide_to(&mut self, role: Profession) {
        self.destination = None;
        self.guide = Some(role);
    }

    pub fn track_place(&mut self, place: Option<Entity>) {
        self.destination = place;
        self.guide = None;
    }

    pub fn clear_waypoint(&mut self) {
        self.track_place(None);
    }

    pub fn destination(&self) -> Option<Entity> {
        self.destination
    }

    pub fn guide(&self) -> Option<Profession> {
        self.guide
    }

    pub fn tracked_story(&self, career: &Career, data: &GameData) -> Option<Story> {
        self.tracked
            .filter(|&s| career.quests.next(data, s).next().is_some())
    }

    pub fn suggested(&self, career: &Career, data: &GameData) -> Option<Profession> {
        self.guide.or_else(|| {
            self.tracked_story(career, data).and_then(|story| {
                career
                    .quests
                    .next(data, story)
                    .find(|&r| career.eligible(data, r).is_ok())
            })
        })
    }
}
