use super::*;
use crate::{
    career::{OpenBoard, OpenVisit},
    flow::Screen,
    input::{Action, BoundKeys, GameplayInputBlocked, InputBlocker},
    session::Session,
    work::WorkFocus,
};
use bevy::{input_focus::InputFocus, prelude::*, ui_widgets::observe, window::PrimaryWindow};
use civic_game::GameData;
use civic_protocol::{SessionOperation, SessionResult};
use civic_ui::{UiAssets, skippable_character_dialogue};

pub(super) fn is_gameplay(screen: Res<State<Screen>>) -> bool {
    screen.get().is_gameplay()
}

pub(super) fn clear_pending(mut pending: ResMut<PendingInteraction>) {
    pending.0 = None;
}

pub(super) fn interact(
    keys: BoundKeys,
    blocked: Res<GameplayInputBlocked>,
    panels: Query<Entity, With<InteractionPanel>>,
    work: Option<Res<WorkFocus>>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    windows: Query<&Window, With<PrimaryWindow>>,
) {
    if work.is_some_and(|f| f.handled)
        || blocked.contains(InputBlocker::PauseMenu)
        || blocked.contains(InputBlocker::Career)
        || blocked.contains(InputBlocker::Console)
        || blocked.contains(InputBlocker::Settings)
        || !windows.single().is_ok_and(|w| w.focused)
        || !keys.just_pressed(Action::Interact)
        || !panels.is_empty()
        || pending.0.is_some()
    {
        return;
    }
    pending.0 = Some(session.request(SessionOperation::Interact));
}

pub(super) fn receive_interaction(
    mut commands: Commands,
    mut focus: ResMut<InputFocus>,
    mut session: ResMut<Session>,
    mut pending: ResMut<PendingInteraction>,
    assets: Res<UiAssets>,
    data: Res<GameData>,
) {
    let Some(id) = pending.0 else { return };
    let Some(reply) = session.take_reply(id) else {
        return;
    };
    pending.0 = None;
    let mut visit = None;
    let result = match reply.result {
        SessionResult::Visit {
            key,
            greeting,
            offers,
            career,
        } => {
            let speaker = data.name(&key).map(str::to_owned);
            let open = OpenVisit {
                key,
                offers,
                career,
            };
            let Some(line) = greeting else {
                commands.trigger(open);
                return;
            };
            visit = Some(open);
            SessionResult::Dialogue {
                speaker,
                messages: vec![line],
            }
        }
        other => other,
    };
    match result {
        SessionResult::CareerBoard => commands.trigger(OpenBoard),
        SessionResult::Dialogue { speaker, messages } => {
            let Some(first) = messages.first() else {
                return;
            };
            focus.clear();
            let mut panel = commands.spawn((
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
                    observe(advance_dialogue),
                    observe(skip_dialogue)
                )],
            ));
            if let Some(visit) = visit {
                panel.insert(visit);
            }
        }
        _ => {}
    }
}
