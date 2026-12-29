//! Shared settings dialog for application and gameplay menus.

use super::*;
use bevy::prelude::*;
use civic_ui::GroupSelection;

pub(super) const CATEGORIES: [&str; 5] =
    ["General", "Controls", "Visual", "Accessibility", "Audio"];

pub(super) fn sync_pages(
    tabs: Query<&GroupSelection, (With<SettingsTabs>, Changed<GroupSelection>)>,
    mut pages: Query<(&SettingsPage, &mut Node)>,
    mut rebinding: ResMut<controls::RebindState>,
) {
    let Ok(selection) = tabs.single() else {
        return;
    };
    if selection.0 != 1 {
        *rebinding = default();
    }
    for (page, mut node) in &mut pages {
        node.display = if page.0 == selection.0 {
            Display::Flex
        } else {
            Display::None
        };
    }
}
