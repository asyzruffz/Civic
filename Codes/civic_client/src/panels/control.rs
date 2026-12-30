//! Shared panel navigation and confirmation controls.
use super::Page;
use bevy::prelude::*;
use civic_game::CareerAction;

#[derive(Component)]
pub(crate) struct PanelRoot;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Control {
    Close,
    Back,
    Shortcut(Page),
    Review(CareerAction),
    CancelReview,
    Page(Page),
    Submit(CareerAction),
}
