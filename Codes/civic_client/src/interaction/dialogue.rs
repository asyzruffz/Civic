use super::*;
use crate::{
    career::OpenVisit,
    flow::Screen,
    input::{Action, BoundKeys, GameplayInputBlocked, InputBlocker},
};
use bevy::{
    input_focus::InputFocus, prelude::*, ui_widgets::Button as WidgetButton, window::PrimaryWindow,
};
use civic_ui::{CharacterDialogue, DialogueAdvance, DialogueSkip};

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
    visits: Query<&OpenVisit>,
    mut dialogues: Query<(&mut CharacterDialogue, &mut DialoguePages)>,
) {
    let Ok((mut dialogue, mut pages)) = dialogues.get_mut(event.entity) else {
        return;
    };
    pages.index += 1;
    if let Some(message) = pages.messages.get(pages.index) {
        dialogue.message.clone_from(message);
    } else if let Ok(parent) = parents.get(event.entity)
        && panels.contains(parent.parent())
    {
        if let Ok(visit) = visits.get(parent.parent()) {
            commands.trigger(visit.clone());
        }
        commands.entity(parent.parent()).despawn();
    }
}

pub(super) fn skip_dialogue(
    event: On<DialogueSkip>,
    mut commands: Commands,
    parents: Query<&ChildOf>,
    panels: Query<(), With<InteractionPanel>>,
    dialogues: Query<(), With<DialoguePages>>,
) {
    if dialogues.contains(event.entity)
        && let Ok(parent) = parents.get(event.entity)
        && panels.contains(parent.parent())
    {
        commands.entity(parent.parent()).despawn();
    }
}

pub(super) fn keyboard_continue(
    keys: BoundKeys,
    blocked: Res<GameplayInputBlocked>,
    windows: Query<&Window, With<PrimaryWindow>>,
    focus: Res<InputFocus>,
    buttons: Query<(), With<WidgetButton>>,
    dialogues: Query<Entity, With<DialoguePages>>,
    mut commands: Commands,
) {
    if blocked.contains(InputBlocker::PauseMenu)
        || blocked.contains(InputBlocker::Console)
        || blocked.contains(InputBlocker::Settings)
        || !windows.single().is_ok_and(|window| window.focused)
        || !keys.just_pressed(Action::Continue)
        || (keys.activates_button() && focus.get().is_some_and(|entity| buttons.contains(entity)))
    {
        return;
    }
    if let Ok(entity) = dialogues.single() {
        commands.trigger(DialogueAdvance { entity });
    }
}
