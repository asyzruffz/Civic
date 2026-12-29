//! Validation and execution of authoritative session requests.

use crate::{animation::AnimationSettings, career, console, scene};
use bevy::prelude::*;
use civic_protocol::{
    SessionChannel, SessionCommand, SessionOperation, SessionReply, SessionResult,
};
use lightyear::prelude::{Connected, MessageReceiver, MessageSender, server::ClientOf};

#[derive(Resource, Default)]
pub(super) struct RequestHistory {
    pub(super) client: Option<Entity>,
    pub(super) last: Option<SessionReply>,
}

pub(super) fn handle_requests(world: &mut World) {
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
            SessionOperation::OpenStorage(key) => world
                .run_system_cached_with(career::open_storage, key)
                .expect("station access system"),
            SessionOperation::Career(action) => world
                .run_system_cached_with(career::execute, action)
                .expect("career request system"),
            SessionOperation::Interact => scene::travel(world).unwrap_or_else(|| {
                world
                    .run_system_cached(career::interact)
                    .expect("world interaction system")
            }),
            SessionOperation::Console(command) => {
                let output = console::execute(&command, world);
                let animation = world.resource::<AnimationSettings>();
                SessionResult::Console {
                    output,
                    walk_reference: animation.walk_reference,
                    run_reference: animation.run_reference,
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
