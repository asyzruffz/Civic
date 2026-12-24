use super::layout::{
    action, actions_row, heading, muted, primary_action, screen_row, section, text,
};
use bevy::prelude::*;
use civic_ui::{GameplayIcon as Icon, UiAssets};

pub fn spawn(parent: &mut ChildSpawnerCommands, assets: &UiAssets) {
    parent.spawn(screen_row()).with_children(|screen| {
        screen.spawn(section(assets, 535.)).with_children(|offer| {
            heading(offer, assets, Icon::Offer, "Ready the arcade");
            muted(offer, assets, "JOB BOARD  /  ALDER MARKET ORGANIZER");
            text(
                offer,
                assets,
                "Inspect the courtyard and confirm vendor access before the market opens.",
            );
            heading(offer, assets, Icon::Objective, "Required for the arcade");
            text(
                offer,
                assets,
                "A route plan covering both entrances and a completed site check.",
            );
            muted(
                offer,
                assets,
                "Route plan received. A courtyard-only result is possible.",
            );
            heading(offer, assets, Icon::Party, "Crew");
            text(
                offer,
                assets,
                "1 Firefighter required; 1 support role optional.",
            );
        });
        screen.spawn(section(assets, 340.)).with_children(|terms| {
            heading(terms, assets, Icon::Deadline, "Offer details");
            text(terms, assets, "Friday 15:00-17:00");
            text(terms, assets, "5 work turns  /  shared job");
            heading(terms, assets, Icon::Reward, "Rewards");
            text(terms, assets, "Full: 80 credits  /  Partial: 45 credits");
            muted(
                terms,
                assets,
                "Deferred: no payment. Firefighter experience reflects completed work.",
            );
            terms.spawn(actions_row()).with_children(|actions| {
                action(actions, assets, "Review loadout");
                primary_action(actions, assets, "Accept offer");
            });
        });
    });
}
