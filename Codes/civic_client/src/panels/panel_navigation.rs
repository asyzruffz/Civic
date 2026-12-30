//! Page navigation and return history.
use bevy::prelude::*;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Page {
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

#[derive(Resource, Default)]
pub(crate) struct PanelNavigation {
    pub page: Page,
    trail: Vec<Page>,
    revision: u64,
}

impl PanelNavigation {
    pub fn open(&self) -> bool {
        self.page != Page::World
    }

    pub(crate) fn close(&mut self) {
        self.trail.clear();
        self.page = Page::World;
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn back_label(&self) -> Option<&'static str> {
        self.trail.last().map(|page| match page {
            Page::Board => "Back to offer",
            Page::Journal => "Back to journal",
            Page::Paths => "Back to career",
            Page::Skills => "Back to skills",
            _ => "Back",
        })
    }

    pub(crate) fn follow(&mut self, page: Page, remember: bool) -> bool {
        let pushed = self.open() && remember;
        if pushed {
            self.trail.push(self.page);
        }
        self.show(page);
        pushed
    }

    pub(crate) fn back(&mut self) -> bool {
        if let Some(page) = self.trail.pop() {
            self.show(page);
            true
        } else {
            self.close();
            false
        }
    }

    pub(crate) fn navigate(&mut self, page: Page) {
        self.trail.clear();
        self.show(page);
    }

    fn show(&mut self, page: Page) {
        self.page = page;
        self.revision = self.revision.wrapping_add(1);
    }

    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
}
