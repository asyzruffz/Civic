//! The application's opening scene and its local menu state.

use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
};

use super::*;

pub(super) fn sync_menu_view(
    view: Res<MenuView>,
    mut panels: Query<(&MenuPanel, &mut Node)>,
    about: Query<Entity, With<AboutButton>>,
    back: Query<Entity, With<BackButton>>,
    mut focus: ResMut<InputFocus>,
) {
    if !view.is_changed() {
        return;
    }
    for (panel, mut node) in &mut panels {
        node.display = if panel.0 == *view {
            Display::Flex
        } else {
            Display::None
        };
    }
    if !view.is_added() {
        let target = match *view {
            MenuView::Main => about.single(),
            MenuView::About => back.single(),
        };
        if let Ok(entity) = target {
            focus.set(entity, FocusCause::Navigated);
        }
    }
}
