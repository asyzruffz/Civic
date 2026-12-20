//! Client connection and server process lifecycle.

use bevy::prelude::*;
use civic_protocol::{SessionChannel, SessionCommand, SessionReply};
use lightyear::prelude::{Connected, MessageReceiver, MessageSender};

use super::state::Session;

pub(super) fn receive_replies(
    mut session: ResMut<Session>,
    mut receivers: Query<&mut MessageReceiver<SessionReply>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut receiver) = receivers.get_mut(link) else {
        return;
    };
    session.replies.extend(receiver.receive());
}

pub(super) fn send_requests(
    mut session: ResMut<Session>,
    mut senders: Query<&mut MessageSender<SessionCommand>, With<Connected>>,
) {
    let Some(link) = session.link else { return };
    let Ok(mut sender) = senders.get_mut(link) else {
        return;
    };
    for request in session.requests.drain(..) {
        sender.send::<SessionChannel>(request);
    }
}
