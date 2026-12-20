use crate::{
    flow::Screen,
    input::{Action, GameplayInputBlocked, InputBlocker, KeyBindings},
    session::Session,
};
use bevy::prelude::*;
use civic_protocol::{SessionOperation, SessionResult};
use civic_ui::{UiAssets, skippable_character_dialogue};

use super::*;

pub(super) fn is_gameplay(screen: Res<State<Screen>>) -> bool {
    screen.get().is_gameplay()
}

pub(super) fn clear_pending(mut pending: ResMut<PendingInteraction>) {
    pending.0 = None;
}

pub(super) fn interact(
    keys: Res<ButtonInput<KeyCode>>,
    bindings: Res<KeyBindings>,
    blocked: Res<GameplayInputBlocked>,
    panels: Query<Entity, With<InteractionPanel>>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
) {
    if blocked.contains(InputBlocker::PauseMenu)
        || blocked.contains(InputBlocker::Console)
        || blocked.contains(InputBlocker::Settings)
        || !windows.single().is_ok_and(|w| w.focused)
        || !bindings.just_pressed(Action::Interact, &keys)
        || !panels.is_empty()
        || pending.0.is_some()
    {
        return;
    }
    pending.0 = Some(session.request(SessionOperation::Interact));
}

pub(super) fn receive_interaction(
    mut commands: Commands,
    mut focus: ResMut<bevy::input_focus::InputFocus>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    assets: Res<UiAssets>,
) {
    let Some(id) = pending.0 else { return };
    let Some(reply) = session.take_reply(id) else {
        return;
    };
    pending.0 = None;
    match reply.result {
        SessionResult::Dialogue { speaker, messages } => {
            let Some(first) = messages.first() else {
                return;
            };
            focus.clear();
            commands.spawn((
                InteractionPanel,
                Node {
                    position_type: PositionType::Absolute,
                    bottom: px(20),
                    width: percent(100),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![(
                    skippable_character_dialogue(&assets, speaker.as_deref(), first.clone()),
                    DialoguePages { messages, index: 0 },
                    bevy::ui_widgets::observe(advance_dialogue),
                    bevy::ui_widgets::observe(skip_dialogue)
                )],
            ));
        }
        _ => {}
    }
}
