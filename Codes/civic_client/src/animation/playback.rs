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
        if let Some(playing) = playing
            && playing.0.node == request.node
            && playing.0.repeating == request.repeating
        {
            if let Some(active) = player.animation_mut(request.node) {
                active.set_speed(request.speed);
            }
            continue;
        }
        let animation = transitions.play(&mut player, request.node, request.fade);
        animation.set_speed(request.speed);
        if request.repeating {
            animation.repeat();
        }
        commands.entity(entity).insert(Playing(*request));
    }
}
