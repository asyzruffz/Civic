//! Gameplay command console.

use crate::console::interface::{Console, ConsoleInput};
use crate::{
    flow::Screen,
    input::{GameplayInputBlocked, InputBlocker},
    session::Session,
};
use bevy::{
    input_focus::{FocusCause, InputFocus},
    prelude::*,
    text::EditableText,
};
use civic_protocol::SessionOperation;

pub(super) fn toggle(
    keys: Res<ButtonInput<KeyCode>>,
    screen: Res<State<Screen>>,
    mut console: ResMut<Console>,
    mut blocked: ResMut<GameplayInputBlocked>,
    mut focus: ResMut<InputFocus>,
    mut inputs: Query<(Entity, &mut EditableText), With<ConsoleInput>>,
    entities: Query<()>,
) {
    let was_open = console.open;
    if !screen.get().is_gameplay()
        || blocked.contains(InputBlocker::PauseMenu)
        || blocked.contains(InputBlocker::Settings)
    {
        console.open = false;
    } else if was_open && keys.just_pressed(KeyCode::Escape) {
        console.open = false;
    } else if keys.just_pressed(KeyCode::Backquote) {
        console.open = !console.open;
    }
    blocked.set(InputBlocker::Console, console.open);
    if console.open != was_open
        && let Ok((_, mut input)) = inputs.single_mut()
    {
        input.clear();
        if console.open {
            console.previous_focus = focus.get();
            // The opening backquote must not enter the field; focus after input dispatch.
        } else if let Some(previous) = console
            .previous_focus
            .take()
            .filter(|entity| entities.contains(*entity))
        {
            focus.set(previous, FocusCause::Navigated);
        } else {
            focus.clear();
        }
    }
}

pub(super) fn submit(
    keys: Res<ButtonInput<KeyCode>>,
    mut console: ResMut<Console>,
    focus: Res<InputFocus>,
    mut inputs: Query<(Entity, &mut EditableText), With<ConsoleInput>>,
    mut session: ResMut<Session>,
) {
    if !console.open || !keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        return;
    }
    let Ok((entity, mut input)) = inputs.single_mut() else {
        return;
    };
    if focus.get() != Some(entity) || input.is_composing() {
        return;
    }
    let command = input.value().to_string();
    let id = session.request(SessionOperation::Console(command.clone()));
    console.output = format!("> {command}\nWaiting for server…");
    console.pending.push((id, Some(command)));
    input.clear();
}
