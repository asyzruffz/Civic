//! Reusable, caller-controlled modal dialog containers.
use crate::{UiAssets, raised_shadow, surface};
use bevy::{
    input_focus::{FocusCause, InputFocus, tab_navigation::TabGroup},
    prelude::*,
};

/// Set `open` to show or hide the dialog; callers choose dismissal behavior.
#[derive(Component, Default)]
pub struct DialogState {
    pub open: bool,
    was_open: bool,
    previous_focus: Option<Entity>,
}

/// Marks the control to focus when a dialog opens.
#[derive(Component)]
pub struct DialogInitialFocus;

/// Full-viewport backdrop. Add a `dialog_panel` child containing your controls.
pub fn dialog() -> impl Bundle {
    (
        DialogState::default(),
        TabGroup::modal(),
        Visibility::Hidden,
        GlobalZIndex(100),
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(Color::srgba(0.12, 0.16, 0.14, 0.45)),
    )
}

/// Styled, responsive content surface for a `dialog`.
pub fn dialog_panel(assets: &UiAssets) -> impl Bundle {
    (
        Node {
            width: px(360),
            max_width: percent(90),
            padding: UiRect::all(px(22)),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            border_radius: BorderRadius::all(px(16)),
            ..default()
        },
        surface(assets.raised.clone(), 20.0),
        raised_shadow(7.0, 15.0),
    )
}

pub(crate) fn sync_dialogs(
    mut focus: ResMut<InputFocus>,
    children: Query<&Children>,
    initial: Query<(), With<DialogInitialFocus>>,
    entities: Query<()>,
    mut dialogs: Query<(Entity, &mut DialogState, &mut Visibility)>,
) {
    for (entity, mut state, mut visibility) in &mut dialogs {
        *visibility = if state.open {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if state.open && !state.was_open {
            state.previous_focus = focus.get();
            if let Some(target) = children
                .iter_descendants(entity)
                .find(|child| initial.contains(*child))
            {
                focus.set(target, FocusCause::Navigated);
            } else {
                focus.clear();
            }
        } else if !state.open && state.was_open {
            if let Some(previous) = state
                .previous_focus
                .take()
                .filter(|e| entities.contains(*e))
            {
                focus.set(previous, FocusCause::Navigated);
            } else {
                focus.clear();
            }
        }
        state.was_open = state.open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_focus_visibility_and_restore_follow_open_state() {
        let mut app = App::new();
        app.init_resource::<InputFocus>()
            .add_systems(Update, sync_dialogs);
        let previous = app.world_mut().spawn_empty().id();
        let dialog = app.world_mut().spawn(dialog()).id();
        let initial = app
            .world_mut()
            .spawn((DialogInitialFocus, ChildOf(dialog)))
            .id();
        app.world_mut()
            .resource_mut::<InputFocus>()
            .set(previous, FocusCause::Navigated);
        app.world_mut().get_mut::<DialogState>(dialog).unwrap().open = true;
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(initial));
        assert_eq!(
            *app.world().get::<Visibility>(dialog).unwrap(),
            Visibility::Inherited
        );
        assert!(app.world().get::<TabGroup>(dialog).unwrap().modal);
        app.world_mut().get_mut::<DialogState>(dialog).unwrap().open = false;
        app.update();
        assert_eq!(app.world().resource::<InputFocus>().get(), Some(previous));
        assert_eq!(
            *app.world().get::<Visibility>(dialog).unwrap(),
            Visibility::Hidden
        );
    }
}
