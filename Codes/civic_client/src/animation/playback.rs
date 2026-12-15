use super::{AnimationRequest, BoundRig, Playing};
use bevy::ecs::query::QueryData;
use bevy::prelude::*;

#[derive(QueryData)]
#[query_data(mutable)]
pub(super) struct Playback {
    entity: Entity,
    request: &'static AnimationRequest,
    playing: Option<&'static Playing>,
    player: &'static mut AnimationPlayer,
    transitions: &'static mut AnimationTransitions,
}

pub(super) fn play_requests(mut commands: Commands, mut rigs: Query<Playback, With<BoundRig>>) {
    for PlaybackItem {
        entity,
        request,
        playing,
        mut player,
        mut transitions,
    } in &mut rigs
    {
        if playing.is_some_and(|playing| playing.0 == *request) {
            continue;
        }
        let animation = transitions.play(&mut player, request.node, request.fade);
        if request.repeating {
            animation.repeat();
        }
        commands.entity(entity).insert(Playing(*request));
    }
}
