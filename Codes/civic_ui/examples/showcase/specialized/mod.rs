//! Gameplay system mockups.
mod careers;
mod community;
mod conversation;
mod district;
mod jobs;
mod layout;
mod loadout;
mod trade;

use bevy::prelude::*;
use civic_ui::{self as ui, UiAssets};

pub fn spawn(
    parent: &mut ChildSpawnerCommands,
    assets: &UiAssets,
    server: &AssetServer,
    page: usize,
) {
    let title = match page {
        1 => "Dialogue",
        2 => "Inventory & loadout",
        3 => "Careers & skills",
        4 => "District & map",
        5 => "Job offer",
        6 => "Company & party",
        7 => "Trade",
        _ => return,
    };
    parent.spawn(ui::text(title, assets.bold.clone(), 30., ui::INK));
    match page {
        1 => conversation::spawn(parent, assets),
        2 => loadout::spawn(parent, assets, server),
        3 => careers::spawn(parent, assets, server),
        4 => district::spawn(parent, assets, server),
        5 => jobs::spawn(parent, assets, server),
        6 => community::spawn(parent, assets, server),
        7 => trade::spawn(parent, assets, server),
        _ => {}
    }
}
