//! Validation and execution of authoritative session requests.

use crate::console::{self, ConsoleState};
use bevy::prelude::*;
use civic_game::{
    Character, Interactable, Interaction, MovementSettings, Position, nearest_interaction,
};
use civic_protocol::{
    SessionChannel, SessionCommand, SessionOperation, SessionReply, SessionResult,
};
use lightyear::prelude::{Connected, MessageReceiver, MessageSender, server::ClientOf};

pub(crate) struct SessionPlugin;

#[derive(Resource, Default)]
struct RequestHistory {
    client: Option<Entity>,
    last: Option<SessionReply>,
}

impl Plugin for SessionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RequestHistory>()
            .init_resource::<ConsoleState>()
            .add_systems(Update, handle_requests);
    }
}

fn handle_requests(
    mut clients: Query<
        (
            Entity,
            &mut MessageReceiver<SessionCommand>,
            &mut MessageSender<SessionReply>,
        ),
        (With<ClientOf>, With<Connected>),
    >,
    player: Query<&Position, With<Character>>,
    targets: Query<(&Position, &Interactable)>,
    mut settings: ResMut<MovementSettings>,
    mut console: ResMut<ConsoleState>,
    mut history: ResMut<RequestHistory>,
) {
    let Ok((client, mut receiver, mut sender)) = clients.single_mut() else {
        *history = RequestHistory::default();
        return;
    };
    if history.client != Some(client) {
        *history = RequestHistory {
            client: Some(client),
            last: None,
        };
    }
    for command in receiver.receive() {
        if let Some(previous) = &history.last {
            if command.id == previous.id {
                sender.send::<SessionChannel>(previous.clone());
                continue;
            }
            if command.id < previous.id {
                continue;
            }
        }
        let result = match command.operation {
            SessionOperation::Interact => {
                let interaction = player.single().ok().and_then(|position| {
                    nearest_interaction(position.0, targets.iter().map(|(p, target)| (p.0, target)))
                });
                match interaction {
                    Some(Interaction::Dialogue { speaker, messages }) => SessionResult::Dialogue {
                        speaker: speaker.clone(),
                        messages: messages.clone(),
                    },
                    None => SessionResult::Rejected("No interaction is in range.".into()),
                }
            }
            SessionOperation::Console(command) => {
                let state = &mut *console;
                let output = console::execute(
                    &command,
                    &mut state.debug,
                    &mut settings,
                    &mut state.animation,
                );
                SessionResult::Console {
                    output,
                    walk_reference: state.animation.walk_reference,
                    run_reference: state.animation.run_reference,
                }
            }
        };
        let reply = SessionReply {
            id: command.id,
            result,
        };
        sender.send::<SessionChannel>(reply.clone());
        history.last = Some(reply);
    }
}
