use crate::{
    flow::Screen,
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
};
use bevy::prelude::*;
use civic_ui::{CharacterDialogue, DialogueAdvance, DialogueSkip};

use super::*;

pub(super) fn block_input(
    mut commands: Commands,
    screen: Res<State<Screen>>,
    panels: Query<Entity, With<InteractionPanel>>,
    mut blocked: ResMut<GameplayInputBlocked>,
) {
    blocked.set(
        InputBlocker::Dialogue,
        screen.get().is_gameplay() && !panels.is_empty(),
    );
    if !screen.get().is_gameplay() {
        for panel in &panels {
            commands.entity(panel).despawn();
        }
    }
}

pub(super) fn advance_dialogue(
    event: On<DialogueAdvance>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    panels: Query<(), With<InteractionPanel>>,
    visits: Query<&crate::career::OpenVisit>,
    mut dialogues: Query<(&mut CharacterDialogue, &mut DialoguePages)>,
) {
    let Ok((mut dialogue, mut pages)) = dialogues.get_mut(event.entity) else {
        return;
    };
    pages.index += 1;
    if let Some(message) = pages.messages.get(pages.index) {
        dialogue.message.clone_from(message);
    } else if let Ok(parent) = parents.get(event.entity) {
        if panels.contains(parent.parent()) {
            if let Ok(visit) = visits.get(parent.parent()) {
                commands.trigger(visit.clone());
            }
            commands.entity(parent.parent()).despawn();
        }
    }
}

pub(super) fn skip_dialogue(
    event: On<DialogueSkip>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    panels: Query<(), With<InteractionPanel>>,
    dialogues: Query<(), With<DialoguePages>>,
) {
    if dialogues.contains(event.entity) {
        if let Ok(parent) = parents.get(event.entity) {
            if panels.contains(parent.parent()) {
                commands.entity(parent.parent()).despawn();
            }
        }
    }
}

pub(super) fn keyboard_continue(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    blocked: Res<GameplayInputBlocked>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    focus: Res<bevy::input_focus::InputFocus>,
    buttons: Query<(), With<bevy::ui_widgets::Button>>,
    dialogues: Query<Entity, With<DialoguePages>>,
    mut commands: Commands,
) {
    if blocked.contains(InputBlocker::PauseMenu)
        || blocked.contains(InputBlocker::Console)
        || blocked.contains(InputBlocker::Settings)
        || !windows.single().is_ok_and(|window| window.focused)
        || !bindings.just_pressed(Action::Continue, &keys)
        || (keys.any_just_pressed([KeyCode::Space, KeyCode::Enter])
            && focus.get().is_some_and(|entity| buttons.contains(entity)))
    {
        return;
    }
    if let Ok(entity) = dialogues.single() {
        commands.trigger(DialogueAdvance { entity });
    }
}
