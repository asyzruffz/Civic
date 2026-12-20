use bevy::prelude::*;

#[derive(Component)]
pub(super) struct InteractionPanel;

#[derive(Resource, Default)]
pub(super) struct PendingInteraction(pub(super) Option<u64>);

#[derive(Component)]
pub(super) struct DialoguePages {
    pub(super) messages: Vec<String>,
    pub(super) index: usize,
}
