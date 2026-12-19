//! Validation and execution of authoritative session requests.

use crate::console;
use bevy::prelude::*;
use civic_game::{Character, Interactable, Interaction, Position, nearest_interaction};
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
            .add_systems(Update, handle_requests);
    }
}

fn handle_requests(world: &mut World) {
    let mut clients = world.query_filtered::<Entity, (
        With<ClientOf>,
        With<Connected>,
        With<MessageReceiver<SessionCommand>>,
        With<MessageSender<SessionReply>>,
    )>();
    let Ok(client) = clients.single(world) else {
        *world.resource_mut::<RequestHistory>() = RequestHistory::default();
        return;
    };
    if world.resource::<RequestHistory>().client != Some(client) {
        *world.resource_mut::<RequestHistory>() = RequestHistory {
            client: Some(client),
            last: None,
        };
    }
    let requests: Vec<_> = world
        .get_mut::<MessageReceiver<SessionCommand>>(client)
        .unwrap()
        .receive()
        .collect();
    for command in requests {
        let previous = world.resource::<RequestHistory>().last.clone();
        if let Some(previous) = previous {
            if command.id == previous.id {
                world
                    .get_mut::<MessageSender<SessionReply>>(client)
                    .unwrap()
                    .send::<SessionChannel>(previous);
                continue;
            }
            if command.id < previous.id {
                continue;
            }
        }
        let result = match command.operation {
            SessionOperation::Interact => {
                let mut player = world.query_filtered::<&Position, With<Character>>();
                let position = player.single(world).ok().map(|position| position.0);
                let mut targets = world.query::<(&Position, &Interactable)>();
                let interaction = position.and_then(|position| {
                    nearest_interaction(
                        position,
                        targets.iter(world).map(|(p, target)| (p.0, target)),
                    )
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
                let output = console::execute(&command, world);
                SessionResult::Console {
                    output,
                    walk_reference: console::value(world, "walk.reference")
                        .expect("animation settings registered"),
                    run_reference: console::value(world, "run.reference")
                        .expect("animation settings registered"),
                }
            }
        };
        let reply = SessionReply {
            id: command.id,
            result,
        };
        let Some(mut sender) = world.get_mut::<MessageSender<SessionReply>>(client) else {
            break;
        };
        sender.send::<SessionChannel>(reply.clone());
        world.resource_mut::<RequestHistory>().last = Some(reply);
    }
}
